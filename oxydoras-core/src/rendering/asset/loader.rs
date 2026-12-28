use std::any::Any;
use std::collections::HashMap;
use std::fmt::{Debug, Formatter};
use std::panic::{self, AssertUnwindSafe};
use std::sync::mpsc::{self, Receiver, SendError, Sender};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::thread;
use tracing::error;
use crate::error::CoreError;
use crate::rendering::asset::{Progress, Tracker};

type Job = Box<dyn FnOnce() + Send>;

/// Fait hors du thread du jeu ce qui prend du temps : lire un fichier, décompresser une image, calculer des mipmaps. Un seul thread, qui prend les
/// demandes dans l'ordre et ne démarre qu'à la première.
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
    jobs: OnceLock<Sender<Job>>,
    progress: Arc<Progress>,
}

impl Loader {
    pub(crate) fn new(progress: Arc<Progress>) -> Self {
        Self { thread: Some(Arc::new(LoaderThread { jobs: OnceLock::new(), progress })) }
    }

    /// Pour les demandes elles-mêmes. Avec une copie du vrai `Loader`, elles garderaient en vie le thread qui les attend, et il ne s'arrêterait plus.
    pub(crate) fn in_place() -> Self {
        Self { thread: None }
    }

    pub(crate) fn run(&self, job: impl FnOnce() + Send + 'static) {
        let Some(LoaderThread { jobs, progress }) = self.thread.as_deref() else { return job() };
        // Échoue si le système a refusé de créer le thread. Le jeu attend alors, mais il marche.
        if let Err(SendError(job)) = jobs.get_or_init(|| start(Arc::clone(progress))).send(Box::new(job)) {
            job();
        }
    }
}

impl Drop for LoaderThread {
    fn drop(&mut self) {
        self.progress.close();
    }
}

fn start(progress: Arc<Progress>) -> Sender<Job> {
    let (sender, receiver): (_, Receiver<Job>) = mpsc::channel();
    let work = move || {
        while let Ok(job) = receiver.recv() {
            if !progress.wait_for_room() {
                break;
            }
            job();
        }
    };
    if let Err(reason) = thread::Builder::new().name("loader".to_string()).spawn(work) {
        error!("[Asset] pas de thread de chargement, donc le jeu attendra chaque ressource : {reason}");
    }
    sender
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

    /// Lance la recette dans le thread de chargement, puis `finish` avec le résultat. Sans effet si la ressource n'en a pas, ou est déjà demandée.
    pub(super) fn request(&self, index: usize, tracker: &Arc<Tracker>, finish: impl FnOnce(Result<T, CoreError>) + Send + 'static) {
        let Some(recipe) = self.lock().get(&index).cloned() else { return };
        if !tracker.request(index) {
            return;
        }
        let tracker = Arc::clone(tracker);
        self.loader.run(move || {
            // Peut-être enlevée pendant l'attente.
            if tracker.is_reading(index) {
                finish(catch_panic(|| recipe()));
            }
        });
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
    use std::sync::mpsc::RecvTimeoutError;
    use std::time::Duration;
    use super::*;
    use crate::rendering::asset::loading::MAX_WAITING;

    #[test]
    fn waits_for_room_in_memory_and_stops_with_its_last_copy() {
        let progress = Arc::new(Progress::default());
        let tracker = Tracker::new(Arc::clone(&progress));
        let loader = Loader::new(Arc::clone(&progress));
        let (sender, receiver) = mpsc::channel();
        let run = |number: u32| {
            let sender = sender.clone();
            loader.run(move || sender.send(number).unwrap());
        };

        // Le GPU n'a pas encore pris ce qui est lu : le thread attend.
        tracker.add(0, MAX_WAITING + 10);
        run(1);
        assert_eq!(receiver.recv_timeout(Duration::from_millis(50)), Err(RecvTimeoutError::Timeout));
        tracker.advance(0, 10);
        assert_eq!(receiver.recv_timeout(Duration::from_secs(10)), Ok(1));

        // Arrêté pendant qu'il attend : la demande 2 disparaît sans être faite.
        tracker.add(1, 10);
        run(2);
        drop(loader);
        drop(sender);
        assert_eq!(receiver.recv_timeout(Duration::from_secs(10)), Err(RecvTimeoutError::Disconnected));
    }
}
