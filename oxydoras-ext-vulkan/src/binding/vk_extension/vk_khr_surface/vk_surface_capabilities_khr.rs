use crate::binding::vk_extension::vk_khr_display::vk_flags::VkSurfaceTransformFlagsKHR;
use crate::binding::vk_extension::vk_khr_surface::vk_flags::VkCompositeAlphaFlagsKHR;
use crate::binding::vk_vulkan_1_0::vk_flags::VkImageUsageFlags;
use crate::binding::vk_vulkan_1_0::vk_types::VkExtent2D;

#[derive(Debug, Default, Clone)]
#[repr(C)]
pub struct VkSurfaceCapabilitiesKHR {
    pub min_image_count: u32,
    pub max_image_count: u32,
    pub current_extent: VkExtent2D,
    pub min_image_extent: VkExtent2D,
    pub max_image_extent: VkExtent2D,
    pub max_image_array_layers: u32,
    pub supported_transforms: VkSurfaceTransformFlagsKHR,
    pub current_transform: VkSurfaceTransformFlagsKHR,
    pub supported_composite_alpha: VkCompositeAlphaFlagsKHR,
    pub supported_usage_flags: VkImageUsageFlags,
}
