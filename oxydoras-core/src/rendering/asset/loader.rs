use std::any::Any;
use std::collections::HashMap;
use std::fmt::{Debug, Formatter};
use std::panic::{self, AssertUnwindSafe};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock};
use std::thread;
use tracing::error;
use crate::error::CoreError;
use crate::rendering::asset::{Progress, Tracker};

/// Fait hors du thread du jeu ce qui prend du temps : lire un fichier, décompresser une image, calculer des mipmaps. Un seul thread, qui prend la
/// demande la plus pressée et ne démarre qu'à la première.
///
/// ```text
/// jeu ── demande ──▶ thread de chargement ── ressource ──▶ Renderer ── morceaux ──▶ GPU
/// ```
///
/// Il s'arrête avec la dernière copie du `Loader`, sans commencer les demandes qui restent.
#[derive(Debug, Clone)]
pub(crate) struct Loader {
    /// `None` : les demandes sont faites sur place.
    thread: Option<Arc<LoaderThread>>,
}

#[derive(Debug)]
struct LoaderThread {
    queue: Arc<Queue>,
    progress: Arc<Progress>,
    /// `false` si le système a refusé de le créer.
    is_started: OnceLock<bool>,
}

/// Une ressource à lire. Sa place dans la file dépend de son [`rank`](Tracker::rank) au moment de choisir, et non à celui de la demande.
struct Job {
    tracker: Arc<Tracker>,
    index: usize,
    work: Box<dyn FnOnce() + Send>,
}

#[derive(Debug, Default)]
struct Queue {
    content: Mutex<QueueContent>,
    changed: Condvar,
}

#[derive(Debug, Default)]
struct QueueContent {
    jobs: Vec<Job>,
    is_closed: bool,
}

impl Debug for Job {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Job").field("index", &self.index).finish_non_exhaustive()
    }
}

impl Loader {
    pub(crate) fn new(progress: Arc<Progress>) -> Self {
        Self { thread: Some(Arc::new(LoaderThread { queue: Arc::default(), progress, is_started: OnceLock::new() })) }
    }

    /// Pour les demandes elles-mêmes. Avec une copie du vrai `Loader`, elles garderaient en vie le thread qui les attend, et il ne s'arrêterait plus.
    pub(crate) fn in_place() -> Self {
        Self { thread: None }
    }

    /// `work` lit la ressource `index` de ce `tracker`. N'est pas appelée si le jeu l'enlève avant.
    pub(crate) fn run(&self, tracker: Arc<Tracker>, index: usize, work: impl FnOnce() + Send + 'static) {
        match self.thread.as_deref() {
            Some(thread) if *thread.is_started.get_or_init(|| thread.start()) => thread.queue.push(Job { tracker, index, work: Box::new(work) }),
            // Sans thread, le jeu attend, mais il marche.
            _ => work(),
        }
    }
}

impl LoaderThread {
    fn start(&self) -> bool {
        let (queue, progress) = (Arc::clone(&self.queue), Arc::clone(&self.progress));
        let work = move || {
            while queue.wait_for_job() && progress.wait_for_room() {
                // Choisie après l'attente : la caméra a pu bouger.
                if let Some(job) = queue.take_first() {
                    (job.work)();
                }
            }
        };
        let thread = thread::Builder::new().name("loader".to_string()).spawn(work);
        thread.inspect_err(|reason| error!("[Asset] pas de thread de chargement, donc le jeu attendra chaque ressource : {reason}")).is_ok()
    }
}

impl Drop for LoaderThread {
    fn drop(&mut self) {
        self.queue.close();
        self.progress.close();
    }
}

impl Queue {
    fn push(&self, job: Job) {
        self.lock().jobs.push(job);
        self.changed.notify_all();
    }

    /// `false` si le jeu est parti.
    fn wait_for_job(&self) -> bool {
        let is_idle = |content: &mut QueueContent| !content.is_closed && content.jobs.is_empty();
        !self.changed.wait_while(self.lock(), is_idle).expect("aucune panique possible pendant que le verrou est tenu").is_closed
    }

    /// La demande la plus pressée. Celles que le jeu a annulées disparaissent.
    fn take_first(&self) -> Option<Job> {
        let jobs = &mut self.lock().jobs;
        jobs.retain(|job| job.tracker.is_reading(job.index));
        let (place, _) = jobs.iter().enumerate().min_by_key(|(_, job)| job.tracker.rank(job.index))?;
        Some(jobs.swap_remove(place))
    }

    fn close(&self) {
        self.lock().is_closed = true;
        self.changed.notify_all();
    }

    fn lock(&self) -> MutexGuard<'_, QueueContent> {
        self.content.lock().expect("aucune panique possible pendant que le verrou est tenu")
    }
}

/// Une panique dans une recette du jeu, ou dans le décodage d'un fichier abîmé, ne doit pas arrêter les chargements suivants.
pub(crate) fn catch_panic<T>(work: impl FnOnce() -> Result<T, CoreError>) -> Result<T, CoreError> {
    panic::catch_unwind(AssertUnwindSafe(work)).unwrap_or_else(|payload| Err(CoreError::AssetPanicked { message: panic_message(&*payload) }))
}

fn panic_message(payload: &(dyn Any + Send)) -> String {
    let text = payload.downcast_ref::<&str>().map(|text| text.to_string());
    text.or_else(|| payload.downcast_ref::<String>().cloned()).unwrap_or_else(|| "sans message".to_string())
}

type Recipe<T> = Arc<dyn Fn() -> Result<T, CoreError> + Send + Sync>;

/// De quoi obtenir les ressources déclarées d'une sorte, par numéro. `T` est prêt à partir vers le GPU. Une recette reste après la lecture, pour
/// pouvoir recommencer.
pub(super) struct Recipes<T> {
    recipes: Arc<Mutex<HashMap<usize, Recipe<T>>>>,
    loader: Loader,
}

impl<T: 'static> Recipes<T> {
    pub(super) fn new(loader: Loader) -> Self {
        Self { recipes: Arc::default(), loader }
    }

    pub(super) fn with_loader(&self, loader: Loader) -> Self {
        Self { recipes: Arc::clone(&self.recipes), loader }
    }

    pub(super) fn insert(&self, index: usize, recipe: impl Fn() -> Result<T, CoreError> + Send + Sync + 'static) {
        self.lock().insert(index, Arc::new(recipe));
    }

    pub(super) fn forget(&self, index: usize) {
        self.lock().remove(&index);
    }

    /// Lance la recette dans le thread de chargement, puis `finish` avec le résultat. Sans effet si la ressource n'en a pas, ou est déjà demandée. `retry` :
    /// voir [`Tracker::request`].
    pub(super) fn request(&self, index: usize, tracker: &Arc<Tracker>, retry: bool, finish: impl FnOnce(Result<T, CoreError>) + Send + 'static) {
        let Some(recipe) = self.lock().get(&index).cloned() else { return };
        if tracker.request(index, retry) {
            self.loader.run(Arc::clone(tracker), index, move || finish(catch_panic(|| recipe())));
        }
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<usize, Recipe<T>>> {
        self.recipes.lock().expect("aucune panique possible pendant que le verrou est tenu")
    }
}

// À la main : `derive` demanderait que `T` se clone, et une fonction ne s'affiche pas.
impl<T> Clone for Recipes<T> {
    fn clone(&self) -> Self {
        Self { recipes: Arc::clone(&self.recipes), loader: self.loader.clone() }
    }
}

impl<T> Debug for Recipes<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Recipes").finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::{self, RecvTimeoutError};
    use std::time::Duration;
    use super::*;
    use crate::rendering::asset::Priority;
    use crate::rendering::asset::loading::MAX_WAITING;

    #[test]
    fn waits_for_room_in_memory_and_stops_with_its_last_copy() {
        let progress = Arc::new(Progress::default());
        let tracker = Arc::new(Tracker::new(Arc::clone(&progress)));
        let loader = Loader::new(Arc::clone(&progress));
        let (sender, receiver) = mpsc::channel();
        let run = |index: usize| {
            let sender = sender.clone();
            tracker.declare(index, None);
            tracker.request(index, false);
            let finished = Arc::clone(&tracker);
            loader.run(Arc::clone(&tracker), index, move || {
                finished.finish(index);
                sender.send(index).unwrap();
            });
        };

        // Le GPU n'a pas encore pris ce qui est lu : le thread attend.
        tracker.add(0, MAX_WAITING + 10);
        (1..=4).for_each(run);
        assert_eq!(receiver.recv_timeout(Duration::from_millis(50)), Err(RecvTimeoutError::Timeout));
        // Pendant ce temps, l'ordre change, et une demande est annulée.
        tracker.force(4, Priority::Urgent);
        tracker.remove(1, || ());
        tracker.advance(0, 10);
        let order: Vec<_> = (0..3).map(|_| receiver.recv_timeout(Duration::from_secs(10)).unwrap()).collect();
        assert_eq!(order, [4, 2, 3]);

        // Arrêté pendant qu'il attend : la dernière demande disparaît sans être faite.
        tracker.add(5, 10);
        run(6);
        drop(loader);
        drop(sender);
        assert_eq!(receiver.recv_timeout(Duration::from_secs(10)), Err(RecvTimeoutError::Disconnected));
    }
}
