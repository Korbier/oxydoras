use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;

/// Allocated by a VkDescriptorPool.
/// Lifetime is managed by the pool.
#[derive(Debug, Copy, Clone)]
pub struct RawDescriptorSet {
    pub(crate) vk_handle: VkNonDispatchableHandle,
}

impl RawDescriptorSet {
    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle
    }
}
