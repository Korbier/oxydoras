//! Ce que le jeu montre : la caméra pour l'instant, puis les objets et les lumières.
//!
//! **Le repère** est celui de glTF : main droite, X vers la droite, Y vers le haut. Sans rotation, une caméra regarde vers -Z. Les
//! distances sont en mètres et les angles en radians. Le passage au repère de Vulkan, où Y descend, se fait dans [`Projection`] et
//! nulle part ailleurs.

mod camera;
mod free_camera;
mod projection;
mod scene_view;

pub use camera::Camera;
pub use free_camera::FreeCamera;
pub use projection::Projection;
pub use scene_view::SceneView;
