use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use crate::rendering::asset::{Handle, Texture};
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
    updates: Sender<TextureUpdate>,
}

/// Les textures en route vers le GPU. Il n'y en a qu'un par [`Textures`] : il va au `Renderer`, qui le donne à
/// [`GpuTextures`](crate::rendering::GpuTextures).
#[derive(Debug)]
pub struct TextureUpdates(Receiver<TextureUpdate>);

#[derive(Debug)]
pub(crate) enum TextureUpdate {
    /// Tous les niveaux de mipmap, du plus grand à un seul pixel.
    Add(Handle<Texture>, Vec<Texture>),
    Remove(Handle<Texture>),
}

impl Textures {
    pub fn new() -> (Self, TextureUpdates) {
        let (sender, receiver) = mpsc::channel();
        (Self { next_id: Arc::default(), updates: sender }, TextureUpdates(receiver))
    }

    /// Envoie une texture au GPU. Elle est prête dès la prochaine frame. Le moteur n'en garde pas de copie.
    ///
    /// Ses niveaux de mipmap sont calculés ici, dans le thread qui appelle. Pour de grandes textures, le faire pendant un chargement.
    pub fn add(&self, texture: Texture) -> Result<Handle<Texture>, CoreError> {
        texture.validate()?;
        let mut levels = vec![texture];
        while let Some(level) = levels.last().and_then(Texture::next_mip_level) {
            levels.push(level);
        }
        let handle = Handle::new(self.next_id.fetch_add(1, Ordering::Relaxed));
        self.push(TextureUpdate::Add(handle, levels));
        Ok(handle)
    }

    /// Libère la mémoire de la texture sur le GPU. Les matériaux qui la citent encore la remplacent par du magenta, pour que l'oubli se voie.
    /// Sans effet si elle est déjà enlevée.
    pub fn remove(&self, texture: Handle<Texture>) {
        self.push(TextureUpdate::Remove(texture));
    }

    fn push(&self, update: TextureUpdate) {
        // N'échoue que si le `Renderer` n'est plus là : le jeu se ferme, et plus rien ne sera dessiné.
        let _ = self.updates.send(update);
    }
}

impl TextureUpdates {
    /// Dans l'ordre d'arrivée. `None` quand il ne reste rien : n'attend jamais.
    pub(crate) fn next(&self) -> Option<TextureUpdate> {
        self.0.try_recv().ok()
    }
}
