//! Ce que le jeu charge ou fabrique, et que le GPU doit recevoir : les meshes, les textures et les matériaux.
//!
//! Le jeu et le rendu ne partagent aucune donnée. Le jeu tient [`Assets`] : il y dépose une ressource, et reçoit un [`Handle`], un
//! simple numéro à mettre dans ses entités. La ressource part dans une file, que le `Renderer` envoie au GPU, quelques Mio par frame, avec
//! [`GpuMeshes`](crate::rendering::GpuMeshes), [`GpuTextures`](crate::rendering::GpuTextures) et [`GpuMaterials`](crate::rendering::GpuMaterials).
//!
//! ```text
//! jeu                                               rendu
//! Meshes ─────── mesh, avec son numéro ───────▶ GpuMeshes         une seule fois
//! Textures ───── texture, avec son numéro ────▶ GpuTextures       une seule fois
//! Materials ──── matériau, avec son numéro ───▶ GpuMaterials      à l'ajout, puis à chaque changement
//! Scene ──────── SceneView : les numéros ─────▶ Renderer          à chaque frame
//! ```
//!
//! Une grosse ressource met donc plusieurs frames à arriver. Un objet n'est dessiné qu'une fois complet : son mesh, son matériau et ses textures.
//! En attendant, le jeu peut lire l'[état](AssetState) de chaque ressource avec son handle, et l'[avancement](Assets::progress) de l'ensemble.

mod handle;
mod loading;
mod material;
mod materials;
mod meshes;
mod texture;
mod textures;

pub use handle::Handle;
pub use loading::{AssetState, LoadingProgress};
pub use material::{Material, Transparency};
pub use materials::{MaterialUpdates, Materials};
pub use meshes::{MeshUpdates, Meshes};
pub use texture::{Texture, TextureKind};
pub use textures::{TextureUpdates, Textures};
pub(crate) use loading::Tracker;
pub(crate) use materials::MaterialUpdate;
pub(crate) use meshes::MeshUpdate;
pub(crate) use textures::TextureUpdate;

use std::sync::{Arc, Mutex};

/// Toutes les ressources du jeu. Se clone comme chacune d'elles : les clones partagent les mêmes ressources.
///
/// ```
/// use oxydoras_core::rendering::asset::Assets;
/// use oxydoras_core::glam::Vec3;
/// use oxydoras_core::rendering::mesh::Shape;
/// use oxydoras_core::scene::Appearance;
///
/// // `updates` est pour le `Renderer`.
/// let (assets, updates) = Assets::new();
/// let red_cube = Appearance::new(assets.meshes.shape(Shape::Cube), assets.materials.color(Vec3::X));
/// ```
#[derive(Debug, Clone)]
pub struct Assets {
    pub meshes: Meshes,
    pub textures: Textures,
    pub materials: Materials,
    progress: Arc<Mutex<LoadingProgress>>,
}

/// Tout ce qui est en route vers le GPU. Il n'y en a qu'un par [`Assets`] : il va au `Renderer`.
#[derive(Debug)]
pub struct AssetUpdates {
    pub meshes: MeshUpdates,
    pub textures: TextureUpdates,
    pub materials: MaterialUpdates,
}

impl Assets {
    pub fn new() -> (Self, AssetUpdates) {
        // Le même pour les trois : un écran de chargement attend tout.
        let progress = Arc::default();
        let (meshes, mesh_updates) = Meshes::tracked_by(Tracker::new(Arc::clone(&progress)));
        let (textures, texture_updates) = Textures::tracked_by(Tracker::new(Arc::clone(&progress)));
        let (materials, material_updates) = Materials::tracked_by(Tracker::new(Arc::clone(&progress)));
        (Self { meshes, textures, materials, progress }, AssetUpdates { meshes: mesh_updates, textures: texture_updates, materials: material_updates })
    }

    /// Où en est le chargement en cours. Pour une barre, et pour savoir quand quitter l'écran de chargement :
    ///
    /// ```
    /// use oxydoras_core::error::CoreError;
    /// use oxydoras_core::rendering::asset::{Assets, Texture};
    ///
    /// # fn main() -> Result<(), CoreError> {
    /// let (assets, _updates) = Assets::new();
    /// assets.textures.add(Texture::from_fn(256, 256, |_, _| [255; 4]))?;
    ///
    /// // Puis, à chaque frame :
    /// let progress = assets.progress();
    /// if progress.is_complete() {
    ///     // lancer la partie
    /// } else {
    ///     println!("{:.0} %, encore {} ressources", progress.fraction() * 100.0, progress.remaining);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// N'avance que si des frames sont dessinées, et si le `Renderer` reçoit les trois sortes de ressources.
    pub fn progress(&self) -> LoadingProgress {
        *self.progress.lock().expect("aucune panique possible pendant que le verrou est tenu")
    }

    /// Le détail du chargement en cours : l'avancement, et l'état de chaque ressource en route. À envoyer aux panneaux, pour
    /// [`loading_window`](crate::rendering::debug::loading_window).
    pub fn loading_report(&self) -> LoadingReport {
        let mut assets = self.textures.loading();
        assets.extend(self.meshes.loading());
        assets.extend(self.materials.loading());
        LoadingReport { progress: self.progress(), assets }
    }
}

/// Une photo du chargement en cours, prise par [`Assets::loading_report`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LoadingReport {
    pub progress: LoadingProgress,

    /// Le nom de chaque ressource en route, comme `Texture#3`, et son état. Les textures, puis les meshes, puis les matériaux.
    pub assets: Vec<(String, AssetState)>,
}
