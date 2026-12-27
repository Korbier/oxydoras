//! Ce qui reste sur le GPU d'une frame à l'autre : les meshes, les textures et les matériaux du jeu, et de quoi les y envoyer.

mod draw_list;
mod gpu_materials;
mod gpu_meshes;
mod gpu_textures;
mod range_allocator;
mod shared_buffer;
mod staging;

pub use gpu_materials::GpuMaterials;
pub use gpu_meshes::{GpuMeshes, MeshRange};
pub use gpu_textures::GpuTextures;
pub use staging::Staging;
