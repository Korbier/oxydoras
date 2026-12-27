use std::slice;
use std::sync::Arc;
use crate::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use crate::wrappers::RawCommandPool;

/// Fourni par `RawCommandPool::allocate_command_buffer`. `Drop` rend sa place au pool, qui la redonnera à un autre.
#[derive(Debug)]
pub struct RawCommandBuffer {
    vk_handle: VkHandle,

    /// Garde en vie le pool, dont la destruction libérerait ce command buffer.
    pool: Arc<RawCommandPool>,
}

impl RawCommandBuffer {
    /// `handle` doit venir de `pool`.
    pub(crate) fn from_handle(pool: &Arc<RawCommandPool>, handle: VkHandle) -> Self {
        Self { vk_handle: handle, pool: Arc::clone(pool) }
    }

    pub(crate) fn pool(&self) -> &Arc<RawCommandPool> {
        &self.pool
    }

    pub fn handle(&self) -> VkHandle {
        self.vk_handle
    }
}

impl Drop for RawCommandBuffer {
    fn drop(&mut self) {
        let device = self.pool.device();
        // SAFETY: le handle vient de `pool`, encore en vie, et `Drop` ne passe qu'une fois. Un seul thread se sert du pool, car
        // `VkHandle` n'est pas `Send`. Le GPU ne doit plus s'en servir : voir `wrappers`.
        unsafe { device.vulkan().v1_0().vk_free_command_buffers(&device.handle(), self.pool.handle(), slice::from_ref(&self.vk_handle)) };
    }
}
