use std::fmt::{Display, Formatter};
use std::sync::{Arc, Mutex, MutexGuard};

/// Où en est une ressource, de son ajout par le jeu jusqu'à son enlèvement. Se lit à tout moment avec son handle, le même du début à la fin :
/// voir [`Textures::state`](crate::rendering::asset::Textures::state).
///
/// ```text
/// Queued ──▶ Uploading ──▶ Ready ──▶ Removed
///                └───────▶ Failed
/// ```
///
/// Les tailles sont en octets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetState {
    /// En mémoire, et en attente de son tour : le GPU n'a encore rien reçu.
    ///
    /// Un matériau attend ainsi ses textures. Il ne pèse presque rien, et sa taille vaut 0.
    Queued { size: u64 },

    /// En cours de copie vers le GPU, un morceau par frame.
    Uploading { sent: u64, size: u64 },

    /// Sur le GPU : tout ce qui s'en sert peut être dessiné.
    Ready,

    /// Le GPU n'avait pas de place. Une texture est alors remplacée par du magenta, et les journaux disent pourquoi.
    Failed,

    /// Enlevée par le jeu, ou jamais ajoutée à cette collection.
    Removed,
}

impl AssetState {
    /// Attendue, mais pas encore prête.
    pub fn is_loading(self) -> bool {
        self.upload().is_some()
    }

    /// Ce qui est envoyé, et la taille totale. `None` si la ressource n'est pas en route.
    fn upload(self) -> Option<(u64, u64)> {
        match self {
            AssetState::Queued { size } => Some((0, size)),
            AssetState::Uploading { sent, size } => Some((sent, size)),
            AssetState::Ready | AssetState::Failed | AssetState::Removed => None,
        }
    }
}

/// Pour l'afficher telle quelle.
impl Display for AssetState {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let mib = |bytes: u64| bytes as f64 / (1024.0 * 1024.0);
        match *self {
            AssetState::Queued { .. } => write!(f, "en attente"),
            AssetState::Uploading { sent, size } => write!(f, "envoi : {:.1} / {:.1} Mio", mib(sent), mib(size)),
            AssetState::Ready => write!(f, "prête"),
            AssetState::Failed => write!(f, "échec"),
            AssetState::Removed => write!(f, "enlevée"),
        }
    }
}

/// L'avancement d'un chargement, toutes ressources confondues : voir [`Assets::progress`](crate::rendering::asset::Assets::progress).
///
/// Un chargement commence avec la première ressource ajoutée quand plus rien n'était en route, et finit quand tout est arrivé. Le suivant repart
/// de zéro. Une ressource enlevée en route ne compte plus.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LoadingProgress {
    /// Les ressources de ce chargement, et celles qui ne sont pas encore prêtes.
    pub count: usize,
    pub remaining: usize,

    /// Les octets à envoyer au GPU, et ceux qui le sont déjà.
    pub size: u64,
    pub sent: u64,
}

impl LoadingProgress {
    /// Plus rien n'est en route. C'est la fin d'un écran de chargement.
    pub fn is_complete(&self) -> bool {
        self.remaining == 0
    }

    /// De 0 à 1, pour une barre. Compte les octets : une grande texture avance plus lentement qu'une petite.
    pub fn fraction(&self) -> f32 {
        if self.is_complete() {
            1.0
        } else if self.size > 0 {
            (self.sent as f64 / self.size as f64) as f32
        } else {
            (self.count - self.remaining) as f32 / self.count as f32
        }
    }
}

/// L'état de toutes les ressources d'une sorte, à la place donnée par leur handle. Le jeu et le rendu le partagent.
#[derive(Debug, Default)]
pub(crate) struct Tracker {
    states: Mutex<Vec<AssetState>>,
    /// Commun aux trois sortes. Toujours verrouillé après `states`.
    progress: Arc<Mutex<LoadingProgress>>,
}

impl Tracker {
    pub(crate) fn new(progress: Arc<Mutex<LoadingProgress>>) -> Self {
        Self { states: Mutex::default(), progress }
    }

    /// Une nouvelle ressource est en route.
    pub(crate) fn add(&self, index: usize, size: u64) {
        let mut states = lock(&self.states);
        // Avec plusieurs threads, les numéros peuvent arriver un peu dans le désordre.
        if states.len() <= index {
            states.resize(index + 1, AssetState::Removed);
        }
        states[index] = AssetState::Queued { size };

        let mut progress = lock(&self.progress);
        if progress.is_complete() {
            *progress = LoadingProgress::default();
        }
        progress.count += 1;
        progress.remaining += 1;
        progress.size += size;
    }

    /// Des octets de plus sont partis. Sans effet sur une ressource enlevée entre-temps, comme les fonctions suivantes.
    pub(crate) fn advance(&self, index: usize, bytes: u64) {
        let mut states = lock(&self.states);
        if let Some(state) = states.get_mut(index)
            && let Some((sent, size)) = state.upload()
        {
            *state = AssetState::Uploading { sent: sent + bytes, size };
            lock(&self.progress).sent += bytes;
        }
    }

    pub(crate) fn finish(&self, index: usize) {
        self.settle(index, AssetState::Ready);
    }

    pub(crate) fn fail(&self, index: usize) {
        self.settle(index, AssetState::Failed);
    }

    fn settle(&self, index: usize, new_state: AssetState) {
        let mut states = lock(&self.states);
        if let Some(state) = states.get_mut(index)
            && let Some((sent, size)) = state.upload()
        {
            *state = new_state;
            let mut progress = lock(&self.progress);
            progress.sent += size - sent;
            progress.remaining -= 1;
        }
    }

    pub(crate) fn remove(&self, index: usize) {
        let mut states = lock(&self.states);
        let Some(state) = states.get_mut(index) else { return };
        if let Some((sent, size)) = state.upload() {
            let mut progress = lock(&self.progress);
            progress.count -= 1;
            progress.remaining -= 1;
            progress.size -= size;
            progress.sent -= sent;
        }
        *state = AssetState::Removed;
    }

    pub(crate) fn state(&self, index: usize) -> AssetState {
        lock(&self.states).get(index).copied().unwrap_or(AssetState::Removed)
    }

    /// Les ressources en route, avec leur numéro.
    pub(crate) fn loading(&self) -> Vec<(usize, AssetState)> {
        lock(&self.states).iter().copied().enumerate().filter(|(_, state)| state.is_loading()).collect()
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().expect("aucune panique possible pendant que le verrou est tenu")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_a_loading() {
        let progress = Arc::default();
        let (textures, materials) = (Tracker::new(Arc::clone(&progress)), Tracker::new(Arc::clone(&progress)));
        let progress = || *progress.lock().unwrap();
        assert!(progress().is_complete() && progress().fraction() == 1.0);

        textures.add(0, 300);
        textures.add(1, 100);
        materials.add(0, 0);
        textures.advance(0, 200);
        assert_eq!(textures.state(0), AssetState::Uploading { sent: 200, size: 300 });
        assert_eq!(textures.state(1), AssetState::Queued { size: 100 });
        assert_eq!(progress(), LoadingProgress { count: 3, remaining: 3, size: 400, sent: 200 });
        assert_eq!(progress().fraction(), 0.5);

        // Ce qui est enlevé en route ne compte plus, et le rendu, qui ne le sait pas encore, n'y change rien.
        textures.remove(0);
        textures.advance(0, 100);
        textures.finish(0);
        assert_eq!(textures.state(0), AssetState::Removed);
        assert_eq!(progress(), LoadingProgress { count: 2, remaining: 2, size: 100, sent: 0 });

        textures.finish(1);
        textures.finish(1); // sans effet
        assert!(!progress().is_complete(), "il reste le matériau");
        assert_eq!(materials.loading(), [(0, AssetState::Queued { size: 0 })]);
        materials.finish(0);
        assert!(progress().is_complete());

        // Le chargement suivant repart de zéro.
        textures.add(2, 50);
        assert_eq!(progress(), LoadingProgress { count: 1, remaining: 1, size: 50, sent: 0 });
        textures.fail(2);
        assert!(progress().is_complete());
        assert_eq!(textures.state(2), AssetState::Failed);
    }
}
