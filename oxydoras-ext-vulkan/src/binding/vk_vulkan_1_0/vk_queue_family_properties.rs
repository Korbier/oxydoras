use crate::binding::vk_vulkan_1_0::vk_flags::VkQueueFlags;
use crate::binding::vk_vulkan_1_0::vk_types::VkExtent3D;

#[repr(C)]
#[derive(Clone, Debug, Default)]
pub struct VkQueueFamilyProperties {
    pub queue_flags: VkQueueFlags,
    pub queue_count: u32,
    pub timestamp_valid_bits: u32,
    pub min_image_transfer_granularity: VkExtent3D,
}
