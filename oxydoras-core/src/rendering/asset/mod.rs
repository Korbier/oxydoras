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
//! Lire un fichier ou calculer une texture prend du temps. Une ressource déclarée, avec [`Textures::declare_file`] ou [`Meshes::declare`], n'est qu'un
//! handle et une recette : un thread de chargement la prépare quand le jeu ou le dessin la demande, pendant que le jeu continue. La plus pressée
//! passe d'abord : voir [`Priority`].
//!
//! Une grosse ressource met donc plusieurs frames à arriver. Un objet n'est dessiné qu'une fois complet : son mesh, son matériau et ses textures.
//! En attendant, le jeu peut lire l'[état](AssetState) de chaque ressource avec son handle, et l'[avancement](Assets::progress) de l'ensemble.

mod handle;
mod loader;
mod loading;
mod material;
mod materials;
mod meshes;
mod priority;
mod texture;
mod textures;

pub use handle::Handle;
pub use loading::{AssetState, LoadingAsset, LoadingProgress};
pub use material::{Material, Transparency};
pub use materials::{MaterialUpdates, Materials};
pub use meshes::{MeshUpdates, Meshes};
pub use priority::{Priority, PriorityDistances};
pub use texture::{Texture, TextureKind};
pub use textures::{TextureUpdates, Textures};
pub(crate) use loader::{Loader, catch_panic};
pub(crate) use loading::{Progress, Tracker};
pub(crate) use materials::MaterialUpdate;
pub(crate) use meshes::MeshUpdate;
pub(crate) use textures::TextureUpdate;

use std::sync::Arc;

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
    progress: Arc<Progress>,
    /// L'état des [modèles](crate::scene::Model). Le reste de ce qui les concerne est dans `scene`, car ils deviennent des entités.
    pub(crate) models: Arc<Tracker>,
    pub(crate) loader: Loader,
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
        // Le même pour tous : un écran de chargement attend tout.
        let progress = Arc::new(Progress::default());
        let tracker = || Tracker::new(Arc::clone(&progress));
        let loader = Loader::new(Arc::clone(&progress));
        let (meshes, mesh_updates) = Meshes::tracked_by(tracker(), loader.clone());
        let (textures, texture_updates) = Textures::tracked_by(tracker(), loader.clone());
        let (materials, material_updates) = Materials::tracked_by(tracker(), textures.clone());
        let models = Arc::new(tracker());
        (Self { meshes, textures, materials, progress, models, loader }, AssetUpdates { meshes: mesh_updates, textures: texture_updates, materials: material_updates })
    }

    /// Les mêmes ressources, à garder dans une demande faite au thread de chargement : voir [`Loader::in_place`].
    pub(crate) fn for_loader(&self) -> Self {
        let loader = Loader::in_place();
        let textures = self.textures.with_loader(loader.clone());
        Self {
            meshes: self.meshes.with_loader(loader.clone()),
            materials: self.materials.with_textures(textures.clone()),
            textures,
            loader,
            ..self.clone()
        }
    }

    /// Change les limites entre les [priorités](Priority) choisies par le moteur, selon la taille du monde. Sans effet sur celles que le jeu impose.
    ///
    /// ```
    /// use oxydoras_core::rendering::asset::{Assets, PriorityDistances};
    ///
    /// let (assets, _updates) = Assets::new(); // `_updates` va au `Renderer`
    /// assets.set_priority_distances(PriorityDistances { high: 200.0, normal: 1000.0 }); // un monde vu d'avion
    /// ```
    pub fn set_priority_distances(&self, distances: PriorityDistances) {
        self.progress.set_distances(distances);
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
    /// Compte tout ce qui est en route. Pour n'attendre qu'une pièce d'un niveau : [`Scene::request`](crate::scene::Scene::request).
    ///
    /// N'avance que si des frames sont dessinées, et si le `Renderer` reçoit les trois sortes de ressources.
    pub fn progress(&self) -> LoadingProgress {
        self.progress.get()
    }

    /// Le détail du chargement en cours : l'avancement, et l'état de chaque ressource en route. À envoyer aux panneaux, pour
    /// [`loading_window`](crate::rendering::debug::loading_window).
    pub fn loading_report(&self) -> LoadingReport {
        let mut assets = self.models.loading("Model");
        assets.extend(self.textures.loading());
        assets.extend(self.meshes.loading());
        assets.sort_by_key(|(rank, _)| *rank);
        // Un matériau n'est pas dans une file : il attend ses textures.
        assets.extend(self.materials.loading().into_iter().map(|(rank, asset)| (rank, LoadingAsset { priority: None, ..asset })));
        LoadingReport { progress: self.progress(), assets: assets.into_iter().map(|(_, asset)| asset).collect() }
    }
}

/// Une photo du chargement en cours, prise par [`Assets::loading_report`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LoadingReport {
    pub progress: LoadingProgress,

    /// Chaque ressource en route, de la plus pressée à la moins pressée, puis les matériaux qui attendent leurs textures.
    pub assets: Vec<LoadingAsset>,
}
