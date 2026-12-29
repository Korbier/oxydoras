//! Ce qui reste sur le GPU d'une frame à l'autre : les meshes, les textures et les matériaux du jeu, et de quoi les y envoyer. Et les
//! lumières, renvoyées à chaque frame.

mod draw_list;
mod gpu_materials;
mod gpu_meshes;
mod gpu_textures;
mod lighting;
mod range_allocator;
mod shared_buffer;
mod sorted_objects;
mod staging;

pub use gpu_materials::GpuMaterials;
pub use gpu_meshes::{GpuMeshes, MeshRange, Skin};
pub use gpu_textures::GpuTextures;
pub use lighting::push_lighting;
pub use sorted_objects::SortedObjects;
pub use staging::Staging;
