use crate::binding::vk_vulkan::VkVulkan;
use crate::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use crate::errors::vk_error::VkError;
use crate::wrappers::device::RawDevice;

#[derive(Debug, Default)]
pub struct RawQueue {
    pub(crate) vk_handle: VkHandle,
    device: Arc<RawDevice>,
}

impl RawQueue {
    pub fn new(raw_device: &RawDevice, indice: u32) -> Result<Self, VkError> {
        
        let mut raw_queue = RawQueue::default();
        raw_device.vulkan().v1_0().vk_get_device_queue(&raw_device.vk_handle, indice, 0, &mut raw_queue.vk_handle);

        Ok(RawQueue {
            raw_queue,
            device: Arc::clone(&raw_device),
        })

    }

    pub fn handle(&self) -> VkHandle {
        self.vk_handle
    }

    pub fn wait_idle(&self) -> Result<(), VkError> {
        self.device.vulkan().v1_0().vk_queue_wait_idle(&self.vk_handle).into_result()
    }
    
}
