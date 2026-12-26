//! Ce que le jeu charge ou fabrique, et que le GPU doit recevoir : les meshes et les matériaux pour l'instant, puis les textures.
//!
//! Le jeu et le rendu ne partagent aucune donnée. Le jeu tient [`Assets`] : il y dépose un mesh ou un matériau, et reçoit un [`Handle`], un
//! simple numéro à mettre dans ses entités. La ressource part dans une file, que le `Renderer` vide à chaque frame avec
//! [`GpuMeshes`](crate::render::GpuMeshes) et [`GpuMaterials`](crate::render::GpuMaterials).
//!
//! ```text
//! jeu                                               rendu
//! Meshes ─────── mesh, avec son numéro ───────▶ GpuMeshes         une seule fois
//! Materials ──── matériau, avec son numéro ───▶ GpuMaterials      à l'ajout, puis à chaque changement
//! Scene ──────── SceneView : les numéros ─────▶ Renderer          à chaque frame
//! ```

mod handle;
mod material;
mod materials;
mod meshes;

pub use handle::Handle;
pub use material::Material;
pub use materials::{MaterialUpdates, Materials};
pub use meshes::{MeshUpdates, Meshes};
pub(crate) use materials::MaterialUpdate;
pub(crate) use meshes::MeshUpdate;

/// Toutes les ressources du jeu. Se clone comme chacune d'elles : les clones partagent les mêmes ressources.
///
/// ```
/// use oxydoras_core::asset::Assets;
/// use oxydoras_core::glam::Vec3;
/// use oxydoras_core::mesh::Shape;
/// use oxydoras_core::scene::Appearance;
///
/// // `updates` est pour le `Renderer`.
/// let (assets, updates) = Assets::new();
/// let red_cube = Appearance::new(assets.meshes.shape(Shape::Cube), assets.materials.color(Vec3::X));
/// ```
#[derive(Debug, Clone)]
pub struct Assets {
    pub meshes: Meshes,
    pub materials: Materials,
}

/// Tout ce qui est en route vers le GPU. Il n'y en a qu'un par [`Assets`] : il va au `Renderer`.
#[derive(Debug)]
pub struct AssetUpdates {
    pub meshes: MeshUpdates,
    pub materials: MaterialUpdates,
}

impl Assets {
    pub fn new() -> (Self, AssetUpdates) {
        let (meshes, mesh_updates) = Meshes::new();
        let (materials, material_updates) = Materials::new();
        (Self { meshes, materials }, AssetUpdates { meshes: mesh_updates, materials: material_updates })
    }
}
