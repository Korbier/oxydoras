use crate::binding::vk_vulkan_1_0::vk_handle::VkHandle;

/// Allocated by a VkCommandPool.
/// Lifetime is managed by the pool.
#[derive(Debug, Default)]
pub struct CommandBuffer {
    pub(crate) vk_handle: VkHandle,
}

impl CommandBuffer {

    pub(crate) fn from_handle(handle: VkHandle,) -> Self {
        Self {
            vk_handle: handle,
        }
    }

    pub fn handle(&self) -> VkHandle {
        self.vk_handle
    }

}
