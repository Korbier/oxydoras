//! Les types de Vulkan qu'il faut pour se servir de toolkit : formats, usages, dispositions, tailles, sommets... Tout est à plat :
//! `use oxydoras_ext_vulkan::toolkit::vk::{VkExtent2D, VkFormat}`.
//!
//! Ce sont ceux du [binding](crate::binding), sans changement. Aucune fonction de Vulkan ici : les objets de toolkit s'en chargent.

// Les valeurs, les options et les petites structures : toutes peuvent servir dans une description.
pub use crate::binding::vk_vulkan_1_0::vk_constants::*;
pub use crate::binding::vk_vulkan_1_0::vk_flags::*;
pub use crate::binding::vk_vulkan_1_0::vk_types::*;

pub use crate::binding::vk_vulkan_1_0::vk_descriptor_set_layout_binding::VkDescriptorSetLayoutBinding;
pub use crate::binding::vk_vulkan_1_0::vk_draw_indexed_indirect_command::VkDrawIndexedIndirectCommand;
pub use crate::binding::vk_vulkan_1_0::vk_image_view_create_info::VkImageSubresourceRange;
pub use crate::binding::vk_vulkan_1_0::vk_physical_device_properties::{VkPhysicalDeviceLimits, VkPhysicalDeviceProperties, VkPhysicalDeviceType};
pub use crate::binding::vk_vulkan_1_0::vk_pipeline_color_blend_attachment_state::VkPipelineColorBlendAttachmentState;
pub use crate::binding::vk_vulkan_1_0::vk_pipeline_vertex_input_state_create_info::{VkVertexInputAttributeDescription, VkVertexInputBindingDescription};
pub use crate::binding::vk_vulkan_1_2::vk_flags::VkResolveModeFlags;
pub use crate::binding::vk_vulkan_1_3::vk_rendering_attachment_info::VkRenderingAttachmentInfo;

// Les handles que renvoient les méthodes `handle()`.
pub use crate::binding::vk_vulkan_1_0::vk_handle::VkHandle;
pub use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;

// La surface et les messages de Vulkan.
pub use crate::binding::vk_extension::vk_debug_utils::vk_debug_utils_messenger_create_info_ext::VkDebugUtilsMessengerCallbackDataEXT;
pub use crate::binding::vk_extension::vk_debug_utils::vk_flags::{VkDebugUtilsMessageSeverityFlagBitsEXT, VkDebugUtilsMessageTypeFlagBitsEXT};
pub use crate::binding::vk_extension::vk_khr_surface::vk_flags::VkCompositeAlphaFlagsKHR;
pub use crate::binding::vk_extension::vk_khr_surface::vk_surface_capabilities_khr::VkSurfaceCapabilitiesKHR;
pub use crate::binding::vk_extension::vk_khr_surface::vk_surface_format_khr::VkSurfaceFormatKHR;
pub use crate::binding::vk_extension::vk_khr_surface::vk_types::{VkColorSpaceKHR, VkPresentModeKHR};

// Charger Vulkan et nommer une extension.
pub use crate::binding::constants::extensions::extension::*;
pub use crate::binding::vk_library::VkLibrary;
pub use crate::binding::vk_load_error::VkLoadError;
pub use crate::binding::vk_name::VkName;
pub use crate::binding::vk_vulkan::VkVulkan;
