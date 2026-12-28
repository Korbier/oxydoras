use std::fmt::{Display, Formatter};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};

/// Où en est une ressource, de sa déclaration par le jeu jusqu'à son enlèvement. Se lit à tout moment avec son handle, le même du début à la fin :
/// voir [`Textures::state`](crate::rendering::asset::Textures::state).
///
/// ```text
///    declare     request      add
///      ▼           ▼          ▼
/// Declared ──▶ Reading ──▶ Queued ──▶ Uploading ──▶ Ready ──▶ Removed
///                 └──────────┴────────────┴───────▶ Failed
/// ```
///
/// Une ressource ajoutée avec `add` est déjà en mémoire : elle commence à `Queued`.
///
/// Les tailles sont en octets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetState {
    /// Le moteur sait comment l'obtenir, mais personne ne l'a demandée. Elle ne compte pas dans l'[avancement](LoadingProgress).
    Declared,

    /// Demandée : le thread de chargement la lit ou la calcule, ou finit d'abord les précédentes. Sa taille n'est pas encore connue.
    Reading,

    /// En mémoire, et en attente de son tour : le GPU n'a encore rien reçu.
    ///
    /// Un matériau attend ainsi ses textures. Il ne pèse presque rien, et sa taille vaut 0.
    Queued { size: u64 },

    /// En cours de copie vers le GPU, un morceau par frame.
    Uploading { sent: u64, size: u64 },

    /// Sur le GPU : tout ce qui s'en sert peut être dessiné.
    Ready,

    /// Illisible, ou sans place sur le GPU. Une texture est alors remplacée par du magenta, un mesh ou un modèle n'est pas dessiné, et les journaux
    /// disent pourquoi.
    Failed,

    /// Enlevée par le jeu, ou jamais ajoutée à cette collection.
    Removed,
}

impl AssetState {
    /// Attendue, mais pas encore prête.
    pub fn is_loading(self) -> bool {
        self == AssetState::Reading || self.upload().is_some()
    }

    /// Ce qui est envoyé, et la taille totale. `None` si la ressource n'est pas en route vers le GPU.
    fn upload(self) -> Option<(u64, u64)> {
        match self {
            AssetState::Queued { size } => Some((0, size)),
            AssetState::Uploading { sent, size } => Some((sent, size)),
            AssetState::Declared | AssetState::Reading | AssetState::Ready | AssetState::Failed | AssetState::Removed => None,
        }
    }
}

/// Pour l'afficher telle quelle.
impl Display for AssetState {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let mib = |bytes: u64| bytes as f64 / (1024.0 * 1024.0);
        match *self {
            AssetState::Declared => write!(f, "déclarée"),
            AssetState::Reading => write!(f, "lecture"),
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
/// Un chargement commence avec la première ressource ajoutée ou demandée quand plus rien n'était en route, et finit quand tout est arrivé. Le suivant repart
/// de zéro. Une ressource enlevée en route ne compte plus.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LoadingProgress {
    /// Les ressources de ce chargement, et celles qui ne sont pas encore prêtes.
    pub count: usize,
    pub remaining: usize,

    /// Celles que le thread de chargement a finies, et celles qu'il doit encore lire. Celles qui étaient déjà en mémoire n'y sont pas.
    pub read: usize,
    pub to_read: usize,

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
    ///
    /// La taille d'une ressource à lire n'est pas connue, donc c'est une estimation : elle recule un peu si la suivante est bien plus grosse.
    pub fn fraction(&self) -> f32 {
        if self.is_complete() {
            1.0
        } else if self.size > 0 {
            // Comme si les octets déjà lus étaient la même part du total que les ressources déjà lues.
            let known = if self.to_read == 0 { 1.0 } else { self.read as f64 / (self.read + self.to_read) as f64 };
            (known * self.sent as f64 / self.size as f64) as f32
        } else {
            (self.count - self.remaining) as f32 / self.count as f32
        }
    }
}

/// Ce qui peut attendre en mémoire que le GPU le prenne, en octets. Au-delà, le thread de chargement fait une pause.
pub(super) const MAX_WAITING: u64 = 256 * 1024 * 1024;

/// L'avancement commun à toutes les sortes de ressources. Le thread de chargement s'y endort quand il a trop d'avance sur le GPU.
#[derive(Debug, Default)]
pub(crate) struct Progress {
    content: Mutex<ProgressContent>,
    changed: Condvar,
}

#[derive(Debug, Default)]
struct ProgressContent {
    loading: LoadingProgress,
    is_closed: bool,
}

impl Progress {
    pub(crate) fn get(&self) -> LoadingProgress {
        lock(&self.content).loading
    }

    fn change(&self, change: impl FnOnce(&mut LoadingProgress)) {
        change(&mut lock(&self.content).loading);
        self.changed.notify_all();
    }

    /// Des ressources de plus sont en route.
    fn begin(&self, change: impl FnOnce(&mut LoadingProgress)) {
        self.change(|loading| {
            if loading.is_complete() {
                *loading = LoadingProgress::default();
            }
            loading.count += 1;
            loading.remaining += 1;
            change(loading);
        });
    }

    /// Attend que la mémoire se vide assez. `false` si le jeu est parti entre-temps.
    pub(super) fn wait_for_room(&self) -> bool {
        let is_full = |content: &mut ProgressContent| !content.is_closed && content.loading.size - content.loading.sent > MAX_WAITING;
        !self.changed.wait_while(lock(&self.content), is_full).expect("aucune panique possible pendant que le verrou est tenu").is_closed
    }

    /// Réveille le thread de chargement, pour qu'il s'arrête.
    pub(super) fn close(&self) {
        lock(&self.content).is_closed = true;
        self.changed.notify_all();
    }
}

/// L'état de toutes les ressources d'une sorte, à la place donnée par leur handle. Le jeu, le thread de chargement et le rendu le partagent.
#[derive(Debug, Default)]
pub(crate) struct Tracker {
    assets: Mutex<Vec<Tracked>>,
    /// Commun à toutes les sortes. Toujours verrouillé après `assets`.
    progress: Arc<Progress>,
}

#[derive(Debug, Clone)]
struct Tracked {
    state: AssetState,
    /// Le fichier d'où elle vient, pour l'afficher.
    name: Option<String>,
}

impl Tracker {
    pub(crate) fn new(progress: Arc<Progress>) -> Self {
        Self { assets: Mutex::default(), progress }
    }

    /// Une nouvelle ressource, que personne n'attend encore.
    pub(crate) fn declare(&self, index: usize, name: Option<String>) {
        self.insert(index, Tracked { state: AssetState::Declared, name });
    }

    /// Une nouvelle ressource, déjà en mémoire.
    pub(crate) fn add(&self, index: usize, size: u64) {
        self.insert(index, Tracked { state: AssetState::Queued { size }, name: None });
        self.progress.begin(|progress| progress.size += size);
    }

    /// Pour une sorte qui n'a pas ses propres numéros : renvoie la place donnée.
    pub(crate) fn insert_next(&self, state: AssetState, name: Option<String>) -> usize {
        let mut assets = lock(&self.assets);
        assets.push(Tracked { state, name });
        assets.len() - 1
    }

    fn insert(&self, index: usize, asset: Tracked) {
        let mut assets = lock(&self.assets);
        // Avec plusieurs threads, les numéros peuvent arriver un peu dans le désordre.
        if assets.len() <= index {
            assets.resize(index + 1, Tracked { state: AssetState::Removed, name: None });
        }
        assets[index] = asset;
    }

    /// Le jeu a besoin d'une ressource déclarée, ou veut réessayer après un échec. `false` si elle est déjà en route, prête ou enlevée.
    pub(crate) fn request(&self, index: usize) -> bool {
        let mut assets = lock(&self.assets);
        let Some(Tracked { state: state @ (AssetState::Declared | AssetState::Failed), .. }) = assets.get_mut(index) else {
            return false;
        };
        *state = AssetState::Reading;
        self.progress.begin(|progress| progress.to_read += 1);
        true
    }

    pub(crate) fn is_reading(&self, index: usize) -> bool {
        self.state(index) == AssetState::Reading
    }

    /// La ressource est lue. `send` l'envoie au rendu, sauf si le jeu l'a enlevée entre-temps. Sous le même verrou que [`remove`](Self::remove) : le
    /// rendu ne peut pas recevoir l'enlèvement avant l'ajout.
    pub(crate) fn finish_reading(&self, index: usize, size: u64, send: impl FnOnce()) {
        let mut assets = lock(&self.assets);
        if let Some(Tracked { state: state @ AssetState::Reading, .. }) = assets.get_mut(index) {
            *state = AssetState::Queued { size };
            self.progress.change(|progress| {
                progress.to_read -= 1;
                progress.read += 1;
                progress.size += size;
            });
            send();
        }
    }

    /// Des octets de plus sont partis. Sans effet sur une ressource enlevée entre-temps, comme les fonctions suivantes.
    pub(crate) fn advance(&self, index: usize, bytes: u64) {
        let mut assets = lock(&self.assets);
        if let Some(Tracked { state, .. }) = assets.get_mut(index)
            && let Some((sent, size)) = state.upload()
        {
            *state = AssetState::Uploading { sent: sent + bytes, size };
            self.progress.change(|progress| progress.sent += bytes);
        }
    }

    /// `false` si elle n'était plus en route.
    pub(crate) fn finish(&self, index: usize) -> bool {
        self.settle(index, AssetState::Ready)
    }

    pub(crate) fn fail(&self, index: usize) -> bool {
        self.settle(index, AssetState::Failed)
    }

    fn settle(&self, index: usize, new_state: AssetState) -> bool {
        let mut assets = lock(&self.assets);
        let Some(Tracked { state, .. }) = assets.get_mut(index) else { return false };
        if *state == AssetState::Reading {
            self.progress.change(|progress| {
                progress.to_read -= 1;
                progress.read += 1;
                progress.remaining -= 1;
            });
        } else if let Some((sent, size)) = state.upload() {
            self.progress.change(|progress| {
                progress.sent += size - sent;
                progress.remaining -= 1;
            });
        } else {
            return false;
        }
        *state = new_state;
        true
    }

    /// `send` prévient le rendu. Renvoie l'état d'avant.
    pub(crate) fn remove(&self, index: usize, send: impl FnOnce()) -> AssetState {
        let mut assets = lock(&self.assets);
        let Some(asset) = assets.get_mut(index) else { return AssetState::Removed };
        let previous = std::mem::replace(&mut asset.state, AssetState::Removed);
        if previous == AssetState::Reading {
            self.progress.change(|progress| {
                progress.count -= 1;
                progress.remaining -= 1;
                progress.to_read -= 1;
            });
        } else if let Some((sent, size)) = previous.upload() {
            self.progress.change(|progress| {
                progress.count -= 1;
                progress.remaining -= 1;
                progress.size -= size;
                progress.sent -= sent;
            });
        }
        send();
        previous
    }

    pub(crate) fn state(&self, index: usize) -> AssetState {
        lock(&self.assets).get(index).map_or(AssetState::Removed, |asset| asset.state)
    }

    /// Les ressources en route : leur nom, ou `kind` et leur numéro, puis leur état.
    pub(crate) fn loading(&self, kind: &str) -> Vec<(String, AssetState)> {
        let assets = lock(&self.assets);
        let loading = assets.iter().enumerate().filter(|(_, asset)| asset.state.is_loading());
        loading.map(|(index, asset)| (asset.name.clone().unwrap_or_else(|| format!("{kind}#{index}")), asset.state)).collect()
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
        let progress = Arc::new(Progress::default());
        let (textures, materials) = (Tracker::new(Arc::clone(&progress)), Tracker::new(Arc::clone(&progress)));
        let progress = || progress.get();
        assert!(progress().is_complete() && progress().fraction() == 1.0);

        textures.add(0, 300);
        textures.add(1, 100);
        materials.add(0, 0);
        textures.advance(0, 200);
        assert_eq!(textures.state(0), AssetState::Uploading { sent: 200, size: 300 });
        assert_eq!(textures.state(1), AssetState::Queued { size: 100 });
        assert_eq!(progress(), LoadingProgress { count: 3, remaining: 3, size: 400, sent: 200, ..Default::default() });
        assert_eq!(progress().fraction(), 0.5);

        // Ce qui est enlevé en route ne compte plus, et le rendu, qui ne le sait pas encore, n'y change rien.
        textures.remove(0, || ());
        textures.advance(0, 100);
        textures.finish(0);
        assert_eq!(textures.state(0), AssetState::Removed);
        assert_eq!(progress(), LoadingProgress { count: 2, remaining: 2, size: 100, sent: 0, ..Default::default() });

        textures.finish(1);
        textures.finish(1); // sans effet
        assert!(!progress().is_complete(), "il reste le matériau");
        assert_eq!(materials.loading("Material"), [("Material#0".to_string(), AssetState::Queued { size: 0 })]);
        materials.finish(0);
        assert!(progress().is_complete());

        // Le chargement suivant repart de zéro.
        textures.add(2, 50);
        assert_eq!(progress(), LoadingProgress { count: 1, remaining: 1, size: 50, sent: 0, ..Default::default() });
        textures.fail(2);
        assert!(progress().is_complete());
        assert_eq!(textures.state(2), AssetState::Failed);
    }

    #[test]
    fn follows_a_reading() {
        let progress = Arc::new(Progress::default());
        let textures = Tracker::new(Arc::clone(&progress));
        for index in 0..4 {
            textures.declare(index, Some(format!("{index}.png")));
        }
        assert_eq!(textures.state(0), AssetState::Declared);
        assert!(progress.get().is_complete(), "personne n'attend une ressource déclarée");

        assert!((0..4).all(|index| textures.request(index)));
        assert!(!textures.request(0), "déjà demandée");
        assert_eq!(progress.get(), LoadingProgress { count: 4, remaining: 4, to_read: 4, ..Default::default() });
        assert_eq!(textures.loading("Texture")[1], ("1.png".to_string(), AssetState::Reading));

        // Une ressource lue sur quatre, à moitié envoyée : un huitième du chemin.
        textures.finish_reading(0, 100, || ());
        textures.advance(0, 50);
        assert_eq!(progress.get().fraction(), 0.125);

        // Enlevée pendant la lecture : elle ne part pas vers le GPU.
        textures.remove(1, || ());
        textures.finish_reading(1, 100, || panic!("le jeu n'en veut plus"));
        assert!(!textures.finish(1));
        assert_eq!(progress.get(), LoadingProgress { count: 3, remaining: 3, read: 1, to_read: 2, size: 100, sent: 50 });

        // Un échec peut être retenté.
        assert!(textures.fail(2));
        assert_eq!(textures.state(2), AssetState::Failed);
        assert!(textures.request(2));

        textures.finish(0);
        textures.finish(2);
        textures.finish(3);
        assert!(progress.get().is_complete());
    }
}
