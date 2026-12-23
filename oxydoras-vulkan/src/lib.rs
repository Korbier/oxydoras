#[cfg(not(target_pointer_width = "64"))]
compile_error!("oxydoras-vulkan ne gère que les systèmes 64 bits");

pub mod binding;
pub mod errors;
pub mod wrappers;
pub mod toolkit;
