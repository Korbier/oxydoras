use std::sync::Arc;
use crate::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use crate::wrappers::RawCommandPool;

/// Fourni par `RawCommandPool::allocate_command_buffer`. Pas de `Drop` : le pool le libère quand il est détruit.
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
