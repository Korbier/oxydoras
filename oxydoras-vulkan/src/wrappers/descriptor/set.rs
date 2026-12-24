use std::sync::Arc;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::wrappers::RawDescriptorPool;

/// Fourni par `RawDescriptorPool::allocate_descriptor_set`. Pas de `Drop` : le pool le libère quand il est détruit.
#[derive(Debug)]
pub struct RawDescriptorSet {
    vk_handle: VkNonDispatchableHandle,

    /// Garde en vie le pool, dont la destruction libérerait ce descriptor set.
    pool: Arc<RawDescriptorPool>,
}

impl RawDescriptorSet {
    /// `handle` doit venir de `pool`.
    pub(crate) fn from_handle(pool: &Arc<RawDescriptorPool>, handle: VkNonDispatchableHandle) -> Self {
        Self { vk_handle: handle, pool: Arc::clone(pool) }
    }

    pub(crate) fn pool(&self) -> &Arc<RawDescriptorPool> {
        &self.pool
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle
    }
}
