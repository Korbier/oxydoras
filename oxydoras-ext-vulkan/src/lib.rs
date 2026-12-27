#[cfg(not(target_pointer_width = "64"))]
compile_error!("oxydoras-ext-vulkan ne gère que les systèmes 64 bits");

pub mod binding;
pub mod errors;
pub mod toolkit;

// Les autres crates passent par toolkit. Les tests de ce crate activent `low-level` pour les wrappers aussi : voir Cargo.toml.
#[cfg(feature = "low-level")]
pub mod wrappers;
#[cfg(not(feature = "low-level"))]
mod wrappers;

// Les exemples de doc/oxydoras-ext-vulkan, compilés par `cargo test`.
#[cfg(doctest)]
mod documentation;
