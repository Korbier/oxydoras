//! Safe Rust wrappers over core Vulkan objects: Device, Instance, Physical Device,
//! Surface, Swapchain, and more.
//!
//! Le préfixe `Raw` les distingue du binding (`VkBufferCreateInfo`) et de toolkit, qui porte les noms simples (`Buffer`).
//!
//! Tous suivent le même modèle :
//!
//! - `RawXxx::new(parent, &description)` crée l'objet Vulkan ;
//! - `handle()` donne son handle, pour appeler le binding ;
//! - `Drop` le détruit.
//!
//! # Ce que les wrappers garantissent
//!
//! C'est ici que se trouvent les blocs `unsafe` qui appellent le binding. Un wrapper garantit que :
//!
//! - son handle est valide tant qu'il existe, et n'est détruit qu'une fois, dans `Drop` ;
//! - ses parents vivent plus longtemps que lui, grâce à un `Arc` ;
//! - un seul thread s'en sert, car les handles ne sont ni `Send` ni `Sync`.
//!
//! # Ce qui reste à l'appelant
//!
//! Le compilateur ne peut pas vérifier ces points. Les validation layers les signalent pendant l'exécution :
//!
//! - attendre que le GPU ait fini, par exemple avec `RawDevice::wait_idle`, avant de laisser partir un objet qu'il utilise ;
//! - ne combiner que des objets du même device ;
//! - avec `bind`, ne pas faire se chevaucher deux ressources dans la même mémoire, et ne mapper qu'une `RawDeviceMemory`
//!   `HOST_VISIBLE`. `RawAllocator` s'en charge avec `with_allocator` ;
//! - donner des descriptions permises par Vulkan et par le GPU : tailles, formats, types de mémoire, extensions activées ;
//! - donner du SPIR-V valide à `RawShaderModule`, qui ne vérifie que son en-tête.

mod buffer;
mod command;
mod context;
mod descriptor;
mod image;
mod memory;
mod pipeline;
mod query_pool;
mod swap_chain;
mod sync;
mod macro_display;

pub use buffer::*;
pub use command::*;
pub use context::*;
pub use descriptor::*;
pub use image::*;
pub use memory::*;
pub use pipeline::*;
pub use query_pool::*;
pub use swap_chain::*;
pub use sync::*;
