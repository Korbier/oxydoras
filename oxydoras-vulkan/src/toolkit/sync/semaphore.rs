use std::sync::Arc;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::errors::vk_error::VkError;
use crate::toolkit::context::device::Device;
use crate::wrappers::{RawDevice, RawSemaphore};

/// Fait attendre un travail du GPU jusqu'à la fin d'un autre, sans passer par le CPU. Pour prévenir le CPU, voir
/// [`Fence`](crate::toolkit::sync::fence::Fence).
///
/// Le garder jusqu'à ce que le GPU ait fini de s'en servir.
#[derive(Debug)]
pub struct Semaphore {
    raw_semaphore: RawSemaphore,
}

impl Semaphore {
    pub fn new(device: &Device) -> Result<Self, VkError> {
        Self::with_raw_device(device.raw())
    }

    /// Pour les objets de toolkit qui n'ont pas de `Device` sous la main.
    pub(crate) fn with_raw_device(raw_device: &Arc<RawDevice>) -> Result<Self, VkError> {
        Ok(Self { raw_semaphore: RawSemaphore::new(raw_device)? })
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.raw_semaphore.handle()
    }

    pub fn raw_semaphore(&self) -> &RawSemaphore {
        &self.raw_semaphore
    }
}
