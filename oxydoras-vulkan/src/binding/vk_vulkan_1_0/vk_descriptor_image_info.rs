use crate::binding::vk_vulkan_1_0::vk_constants::VkImageLayout;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;

#[repr(C)]
#[derive(Debug)]
pub struct VkDescriptorImageInfo {
    pub sampler: VkNonDispatchableHandle,
    pub image_view: VkNonDispatchableHandle,
    pub image_layout: VkImageLayout,
}

