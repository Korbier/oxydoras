use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use crate::rendering::asset::{AssetState, Handle, Texture, Tracker};
use crate::error::CoreError;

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
#[derive(Debug, Clone)]
pub struct Textures {
    next_id: Arc<AtomicU32>,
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
    Remove(Handle<Texture>),
}

impl Textures {
    pub fn new() -> (Self, TextureUpdates) {
        Self::tracked_by(Tracker::default())
    }

    pub(super) fn tracked_by(tracker: Tracker) -> (Self, TextureUpdates) {
        let (sender, receiver) = mpsc::channel();
        let tracker = Arc::new(tracker);
        (Self { next_id: Arc::default(), tracker: Arc::clone(&tracker), updates: sender }, TextureUpdates { receiver, tracker })
    }

    /// Envoie une texture au GPU. Elle est prête dès la prochaine frame, ou après quelques-unes si elle est grande : voir [`state`](Self::state).
    /// Le moteur n'en garde pas de copie.
    ///
    /// Ses niveaux de mipmap sont calculés ici, dans le thread qui appelle. Pour de grandes textures, le faire pendant un chargement.
    pub fn add(&self, texture: Texture) -> Result<Handle<Texture>, CoreError> {
        texture.validate()?;
        let mut levels = vec![texture];
        while let Some(level) = levels.last().and_then(Texture::next_mip_level) {
            levels.push(level);
        }
        let handle = Handle::new(self.next_id.fetch_add(1, Ordering::Relaxed));
        // Avant l'envoi : le rendu peut la recevoir aussitôt.
        self.tracker.add(handle.index(), levels.iter().map(|level| size_of_val(&level.pixels[..]) as u64).sum());
        self.push(TextureUpdate::Add(handle, levels));
        Ok(handle)
    }

    /// Libère la mémoire de la texture sur le GPU. Les matériaux qui la citent encore la remplacent par du magenta, pour que l'oubli se voie.
    /// Sans effet si elle est déjà enlevée.
    ///
    /// Pour en changer pendant le jeu, ajouter d'abord la nouvelle, et n'enlever l'ancienne qu'une fois la nouvelle [prête](Self::state) : le matériau
    /// garde l'ancienne en attendant.
    pub fn remove(&self, texture: Handle<Texture>) {
        self.tracker.remove(texture.index());
        self.push(TextureUpdate::Remove(texture));
    }

    /// Où en est cette texture. À jour à chaque frame, et lisible de partout.
    pub fn state(&self, handle: Handle<Texture>) -> AssetState {
        self.tracker.state(handle.index())
    }

    /// Tout ce qui est en route, avec son nom.
    pub(super) fn loading(&self) -> Vec<(String, AssetState)> {
        self.tracker.loading().into_iter().map(|(index, state)| (format!("{:?}", Handle::<Texture>::new(index as u32)), state)).collect()
    }

    fn push(&self, update: TextureUpdate) {
        // N'échoue que si le `Renderer` n'est plus là : le jeu se ferme, et plus rien ne sera dessiné.
        let _ = self.updates.send(update);
    }
}

impl TextureUpdates {
    /// Dans l'ordre d'arrivée. `None` quand il ne reste rien : n'attend jamais.
    pub(crate) fn next(&self) -> Option<TextureUpdate> {
        self.receiver.try_recv().ok()
    }
}
