use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use tracing::error;
use crate::error::{CoreError, ErrorReport};
use crate::rendering::asset::loader::Recipes;
use crate::rendering::asset::priority::Rank;
use crate::rendering::asset::{AssetState, Handle, Loader, LoadingAsset, Priority, Progress, Texture, TextureKind, Tracker};

/// Les textures du jeu, côté jeu. Comme [`Meshes`](crate::rendering::asset::Meshes), se clone pour servir à plusieurs endroits et dans d'autres threads.
///
/// ```
/// use oxydoras_core::rendering::asset::{Assets, Material, Texture};
/// use oxydoras_core::error::CoreError;
///
/// # fn main() -> Result<(), CoreError> {
/// // `updates` est pour le `Renderer`.
/// let (assets, updates) = Assets::new();
///
/// let stripes = assets.textures.add(Texture::from_fn(64, 64, |x, _| if x % 16 < 8 { [200, 30, 30, 255] } else { [255; 4] }))?;
/// let fabric = assets.materials.add(Material::textured(stripes));
/// # Ok(())
/// # }
/// ```
///
/// Pour ne pas bloquer le jeu, déclarer la texture au lieu de l'ajouter. Le handle sert tout de suite, et l'image est lue ou calculée dans un autre
/// thread, une fois demandée :
///
/// ```no_run
/// use oxydoras_core::rendering::asset::{Assets, Material, TextureKind};
///
/// let (assets, updates) = Assets::new();
/// let rock = assets.textures.declare_file("rock.png", TextureKind::Color);
/// let cliff = assets.materials.add(Material::textured(rock)); // montré à l'arrivée de l'image
/// assets.textures.request(rock);
/// ```
#[derive(Debug, Clone)]
pub struct Textures {
    next_id: Arc<AtomicU32>,
    recipes: Recipes<Vec<Texture>>,
    tracker: Arc<Tracker>,
    updates: Sender<TextureUpdate>,
}

/// Les textures en route vers le GPU. Il n'y en a qu'un par [`Textures`] : il va au `Renderer`, qui le donne à
/// [`GpuTextures`](crate::rendering::GpuTextures).
#[derive(Debug)]
pub struct TextureUpdates {
    receiver: Receiver<TextureUpdate>,
    pub(crate) tracker: Arc<Tracker>,
}

#[derive(Debug)]
pub(crate) enum TextureUpdate {
    /// Tous les niveaux de mipmap, du plus grand à un seul pixel.
    Add(Handle<Texture>, Vec<Texture>),
    /// Enlevée par le jeu, ou illisible : elle est remplacée par du magenta.
    Remove(Handle<Texture>),
}

impl Textures {
    pub fn new() -> (Self, TextureUpdates) {
        let progress = Arc::new(Progress::default());
        Self::tracked_by(Tracker::new(Arc::clone(&progress)), Loader::new(progress))
    }

    pub(super) fn tracked_by(tracker: Tracker, loader: Loader) -> (Self, TextureUpdates) {
        let (sender, receiver) = mpsc::channel();
        let tracker = Arc::new(tracker);
        (Self { next_id: Arc::default(), recipes: Recipes::new(loader), tracker: Arc::clone(&tracker), updates: sender }, TextureUpdates { receiver, tracker })
    }

    /// Les mêmes textures, avec un autre `Loader`.
    pub(super) fn with_loader(&self, loader: Loader) -> Self {
        Self { recipes: self.recipes.with_loader(loader), ..self.clone() }
    }

    /// Une texture à lire dans un fichier PNG ou JPEG, avec [`Texture::load`]. Rien n'est lu avant la [demande](Self::request).
    pub fn declare_file(&self, path: impl Into<PathBuf>, kind: TextureKind) -> Handle<Texture> {
        let path = path.into();
        self.insert(Some(path.display().to_string()), move || Texture::load(&path, kind))
    }

    /// Une texture à calculer. `recipe` est appelée dans le thread de chargement, après la [demande](Self::request), et de nouveau si le jeu redemande
    /// la texture après un échec.
    ///
    /// ```
    /// use oxydoras_core::rendering::asset::{Assets, Texture};
    ///
    /// let (assets, _updates) = Assets::new(); // `_updates` va au `Renderer`
    /// let noise = assets.textures.declare(|| Ok(Texture::from_fn(1024, 1024, |x, y| [(x * y) as u8, x as u8, y as u8, 255])));
    /// ```
    pub fn declare(&self, recipe: impl Fn() -> Result<Texture, CoreError> + Send + Sync + 'static) -> Handle<Texture> {
        self.insert(None, recipe)
    }

    fn insert(&self, name: Option<String>, recipe: impl Fn() -> Result<Texture, CoreError> + Send + Sync + 'static) -> Handle<Texture> {
        let handle = self.next_handle();
        self.recipes.insert(handle.index(), move || with_mip_levels(recipe()?));
        self.tracker.declare(handle.index(), name);
        handle
    }

    /// Demande une texture déclarée. Elle arrive toute seule, quelques frames plus tard : voir [`state`](Self::state). Sans effet si elle est déjà en
    /// route ou prête. Le moteur le fait seul pour ce qui est dessiné : à appeler pour préparer la suite.
    ///
    /// Si elle est illisible, les journaux disent pourquoi, et du magenta la remplace. La demander de nouveau relance la lecture.
    pub fn request(&self, handle: Handle<Texture>) {
        self.start(handle, true);
    }

    /// Comme [`request`](Self::request), avec une priorité qui ne dépend plus de la distance. Appelée de nouveau, elle la change, tant que la texture
    /// attend. Marche aussi pour une texture déjà en mémoire, qui attend le GPU.
    pub fn request_with(&self, handle: Handle<Texture>, priority: Priority) {
        self.tracker.force(handle.index(), priority);
        self.start(handle, true);
    }

    /// Demandée avec d'autres. Ne remplace pas une priorité plus pressée.
    pub(crate) fn raise(&self, handle: Handle<Texture>, priority: Priority) {
        self.tracker.raise(handle.index(), priority);
        self.start(handle, false);
    }

    /// Un objet dessiné s'en sert.
    pub(crate) fn request_seen(&self, handle: Handle<Texture>, distance: f32) {
        self.tracker.see(handle.index(), distance);
        self.start(handle, false);
    }

    fn start(&self, handle: Handle<Texture>, retry: bool) {
        if !self.tracker.can_start(handle.index(), retry) {
            return;
        }
        let (tracker, updates) = (Arc::clone(&self.tracker), self.updates.clone());
        self.recipes.request(handle.index(), &self.tracker, retry, move |levels| match levels {
            Ok(levels) => tracker.finish_reading(handle.index(), size(&levels), || send(&updates, TextureUpdate::Add(handle, levels))),
            Err(reason) => {
                error!("{handle:?} est remplacée par du magenta : {}", ErrorReport::from(reason));
                send(&updates, TextureUpdate::Remove(handle));
                tracker.fail(handle.index());
            }
        });
    }

    /// Envoie une texture au GPU. Elle est prête dès la prochaine frame, ou après quelques-unes si elle est grande : voir [`state`](Self::state).
    /// Le moteur n'en garde pas de copie.
    ///
    /// Ses niveaux de mipmap sont calculés ici, dans le thread qui appelle. Pour une grande texture, préférer [`declare`](Self::declare).
    pub fn add(&self, texture: Texture) -> Result<Handle<Texture>, CoreError> {
        let levels = with_mip_levels(texture)?;
        let handle = self.next_handle();
        // Avant l'envoi : le rendu peut la recevoir aussitôt.
        self.tracker.add(handle.index(), size(&levels));
        send(&self.updates, TextureUpdate::Add(handle, levels));
        Ok(handle)
    }

    fn next_handle(&self) -> Handle<Texture> {
        Handle::new(self.next_id.fetch_add(1, Ordering::Relaxed))
    }

    /// Libère la mémoire de la texture sur le GPU. Les matériaux qui la citent encore la remplacent par du magenta, pour que l'oubli se voie.
    /// Sans effet si elle est déjà enlevée.
    ///
    /// Pour en changer pendant le jeu, ajouter d'abord la nouvelle, et n'enlever l'ancienne qu'une fois la nouvelle [prête](Self::state) : le matériau
    /// garde l'ancienne en attendant.
    pub fn remove(&self, texture: Handle<Texture>) {
        self.recipes.forget(texture.index());
        self.tracker.remove(texture.index(), || send(&self.updates, TextureUpdate::Remove(texture)));
    }

    pub(crate) fn tracker(&self) -> &Tracker {
        &self.tracker
    }

    /// Où en est cette texture. À jour à chaque frame, et lisible de partout.
    pub fn state(&self, handle: Handle<Texture>) -> AssetState {
        self.tracker.state(handle.index())
    }

    /// Tout ce qui est en route, avec son nom.
    pub(super) fn loading(&self) -> Vec<(Rank, LoadingAsset)> {
        self.tracker.loading("Texture")
    }
}

/// N'échoue que si le `Renderer` n'est plus là : le jeu se ferme, et plus rien ne sera dessiné.
fn send(updates: &Sender<TextureUpdate>, update: TextureUpdate) {
    let _ = updates.send(update);
}

/// Tous les niveaux de mipmap, à partir de la texture elle-même.
fn with_mip_levels(texture: Texture) -> Result<Vec<Texture>, CoreError> {
    texture.validate()?;
    let mut levels = vec![texture];
    while let Some(level) = levels.last().and_then(Texture::next_mip_level) {
        levels.push(level);
    }
    Ok(levels)
}

fn size(levels: &[Texture]) -> u64 {
    levels.iter().map(|level| size_of_val(&level.pixels[..]) as u64).sum()
}

impl TextureUpdates {
    /// Dans l'ordre d'arrivée. `None` quand il ne reste rien : n'attend jamais.
    pub(crate) fn next(&self) -> Option<TextureUpdate> {
        self.receiver.try_recv().ok()
    }
}
