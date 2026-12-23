use crate::binding::vk_vulkan::VkVulkan;
use crate::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use crate::errors::vk_error::VkError;
use crate::wrappers::device::RawDevice;

#[derive(Debug, Default)]
pub struct RawQueue {
    pub(crate) vk_handle: VkHandle,
}

impl RawQueue {
    pub fn new(vk_vulkan: &VkVulkan, raw_device: &RawDevice, indice: u32) -> Result<Self, VkError> {
        let mut raw_queue = RawQueue::default();
        vk_vulkan.v1_0().vk_get_device_queue(&raw_device.vk_handle, indice, 0, &mut raw_queue.vk_handle);

        Ok(raw_queue)
    }

    pub fn handle(&self) -> VkHandle {
        self.vk_handle
    }
}
