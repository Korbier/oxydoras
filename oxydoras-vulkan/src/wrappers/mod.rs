//! Safe Rust wrappers over core Vulkan objects: Device, Instance, Physical Device,
//! Surface, Swapchain, and more.
//!
//! Le préfixe `Raw` les distingue du binding (`VkBuffer`) et de toolkit, qui porte les noms simples (`Buffer`).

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
pub mod macro_display;
pub mod pipeline;
pub mod queue;
pub mod device_memory;
