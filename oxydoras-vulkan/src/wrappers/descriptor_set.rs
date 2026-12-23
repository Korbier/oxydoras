use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;

/// Allocated by a VkDescriptorPool.
/// Lifetime is managed by the pool.
#[derive(Debug, Default, Copy, Clone)]
pub struct DescriptorSet {
    pub(crate) vk_handle: VkNonDispatchableHandle,
}

impl DescriptorSet {

    pub(crate) fn _from_handle(handle: VkNonDispatchableHandle,) -> Self {
        Self {
            vk_handle: handle,
        }
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle
    }

}
