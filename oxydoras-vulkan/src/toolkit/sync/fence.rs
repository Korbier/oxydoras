use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::errors::vk_error::VkError;
use crate::toolkit::context::device::Device;
use crate::wrappers::RawFence;

pub use crate::wrappers::RawFenceDescription as FenceDescription;

/// Prévient le CPU que le GPU a fini un envoi. À donner à [`Queue::submit`](crate::toolkit::context::queue::Queue::submit).
///
/// La garder jusqu'à ce que le GPU l'ait signalée.
#[derive(Debug)]
pub struct Fence {
    raw_fence: RawFence,
}

impl Fence {
    pub fn new(device: &Device, description: &FenceDescription) -> Result<Self, VkError> {
        Ok(Self { raw_fence: RawFence::new(device.raw(), description)? })
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.raw_fence.handle()
    }

    pub fn raw_fence(&self) -> &RawFence {
        &self.raw_fence
    }

    /// `true` si la fence est signalée, `false` si `timeout`, en nanosecondes, est écoulé avant.
    ///
    /// Un `timeout` de 0 n'attend pas : il indique seulement si le GPU a fini.
    pub fn wait_for(&self, timeout: u64) -> Result<bool, VkError> {
        self.raw_fence.wait_for(timeout)
    }

    /// À appeler avant de la redonner à `Queue::submit`, quand aucun envoi en cours ne doit plus la signaler.
    pub fn reset(&self) -> Result<(), VkError> {
        self.raw_fence.reset()
    }
}
