//! Ce que le jeu charge ou fabrique, et que le GPU doit recevoir : les meshes pour l'instant, puis les matériaux et les textures.
//!
//! Le jeu et le rendu ne partagent aucune donnée. Le jeu tient [`Meshes`] : il y dépose un mesh, et reçoit un [`Handle`], un simple numéro à
//! mettre dans ses entités. Le mesh part dans une file, que le `Renderer` vide à chaque frame avec
//! [`GpuMeshes`](crate::render::GpuMeshes).
//!
//! ```text
//! jeu                                       rendu
//! Meshes ──── mesh, avec son numéro ────▶ GpuMeshes      une seule fois
//! Scene ───── SceneView : les numéros ──▶ Renderer       à chaque frame
//! ```

mod handle;
mod meshes;

pub use handle::Handle;
pub use meshes::{MeshUpdates, Meshes};
pub(crate) use meshes::MeshUpdate;
