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
    /// `indice` est une famille de queues, demandée dans `RawDeviceDescription`.
    pub fn new(device: &Arc<RawDevice>, indice: u32) -> Result<Self, VkError> {
        if !device.has_queue_family(indice) {
            return Err(VkError::DeviceQueueFamilyNotRequested { family: indice });
        }

        let mut vk_handle = VkHandle::default();
        // SAFETY: le device a créé une queue de cette famille, vérifié au-dessus.
        unsafe { device.vulkan().v1_0().vk_get_device_queue(&device.vk_handle, indice, 0, &mut vk_handle) };

        Ok(Self { vk_handle, device: Arc::clone(device) })
    }

    pub fn handle(&self) -> VkHandle {
        self.vk_handle
    }

    pub fn wait_idle(&self) -> Result<(), VkError> {
        // SAFETY: la queue appartient au device, encore vivant. `RawQueue` n'est pas `Send` : un seul thread s'en sert.
        unsafe { self.device.vulkan().v1_0().vk_queue_wait_idle(&self.vk_handle) }.into_result()
    }
}
