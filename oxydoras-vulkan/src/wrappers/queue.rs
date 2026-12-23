use std::sync::Arc;
use crate::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use crate::errors::vk_error::VkError;
use crate::wrappers::device::RawDevice;

/// Pas de `Drop` : les queues appartiennent au device, qui les détruit avec lui.
#[derive(Debug)]
pub struct RawQueue {
    pub(crate) vk_handle: VkHandle,
    device: Arc<RawDevice>,
}

impl RawQueue {
    pub fn new(device: &Arc<RawDevice>, indice: u32) -> Result<Self, VkError> {
        let mut vk_handle = VkHandle::default();
        device.vulkan().v1_0().vk_get_device_queue(&device.vk_handle, indice, 0, &mut vk_handle);

        Ok(Self { vk_handle, device: Arc::clone(device) })
    }

    pub fn handle(&self) -> VkHandle {
        self.vk_handle
    }

    pub fn wait_idle(&self) -> Result<(), VkError> {
        self.device.vulkan().v1_0().vk_queue_wait_idle(&self.vk_handle).into_result()
    }
}
