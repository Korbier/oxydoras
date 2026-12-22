use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_types::VkDeviceSize;

#[repr(C)]
#[derive(Debug)]
pub struct VkDescriptorBufferInfo {
    pub buffer: VkNonDispatchableHandle,
    pub offset: VkDeviceSize,
    pub range: VkDeviceSize,
}

