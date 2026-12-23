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

pub mod device;
pub mod instance;
pub mod physical_device;
pub mod surface;
pub mod pipeline_layout;
pub mod shader_module;
pub mod image;
pub mod image_view;
pub mod command_pool;
pub mod command_buffer;
pub mod semaphore;
pub mod fence;
pub mod buffer;
pub mod descriptor_set_layout;
pub mod descriptor_pool;
pub mod descriptor_set;
pub mod sampler;
pub mod swap_chain;
pub mod swap_chain_image;
pub mod debugger;
mod macro_display;
pub mod pipeline;
pub mod queue;
pub mod device_memory;
pub mod allocator;
pub mod allocation;
