use std::sync::Arc;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::wrappers::descriptor_pool::RawDescriptorPool;

/// Fourni par un `RawDescriptorPool`. Pas de `Drop` : le pool le libère quand il est détruit.
#[derive(Debug)]
pub struct RawDescriptorSet {
    pub(crate) vk_handle: VkNonDispatchableHandle,

    /// Garde en vie le pool, dont la destruction libérerait ce descriptor set.
    _pool: Arc<RawDescriptorPool>,
}

impl RawDescriptorSet {
    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle
    }
}
