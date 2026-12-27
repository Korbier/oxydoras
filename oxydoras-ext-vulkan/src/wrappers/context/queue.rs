use std::sync::Arc;
use crate::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use crate::errors::vk_error::VkError;
use crate::wrappers::RawDevice;

/// Pas de `Drop` : les queues appartiennent au device, qui les détruit avec lui.
#[derive(Debug)]
pub struct RawQueue {
    vk_handle: VkHandle,
    queue_family_index: u32,
    device: Arc<RawDevice>,
}

impl RawQueue {
    /// `queue_family_index` est une famille de queues, demandée dans `RawDeviceDescription`.
    pub fn new(device: &Arc<RawDevice>, queue_family_index: u32) -> Result<Self, VkError> {
        if !device.has_queue_family(queue_family_index) {
            return Err(VkError::DeviceQueueFamilyNotRequested { family: queue_family_index });
        }

        let mut vk_handle = VkHandle::default();
        // SAFETY: le device a créé une queue de cette famille, vérifié au-dessus.
        unsafe { device.vulkan().v1_0().vk_get_device_queue(&device.handle(), queue_family_index, 0, &mut vk_handle) };

        Ok(Self { vk_handle, queue_family_index, device: Arc::clone(device) })
    }

    pub(crate) fn device(&self) -> &Arc<RawDevice> {
        &self.device
    }

    pub fn handle(&self) -> VkHandle {
        self.vk_handle
    }

    pub fn queue_family_index(&self) -> u32 {
        self.queue_family_index
    }

    pub fn wait_idle(&self) -> Result<(), VkError> {
        // SAFETY: la queue appartient au device, encore vivant. `RawQueue` n'est pas `Send` : un seul thread s'en sert.
        unsafe { self.device.vulkan().v1_0().vk_queue_wait_idle(&self.vk_handle) }.into_result()
    }
}
