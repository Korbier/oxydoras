use crate::binding::vk_vulkan::VkVulkan;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::errors::vk_error::VkError;

#[derive(Debug, Default)]
pub struct RawSurface {
    pub(crate) vk_handle: VkNonDispatchableHandle,
}

/// Allocated by a window context.
impl RawSurface {
    pub fn from_handle(surface_handle: *mut u64) -> Result<Self, VkError> {
        let surface = RawSurface { vk_handle: VkNonDispatchableHandle::from(surface_handle) };

        Ok(surface)
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle
    }

    pub fn destroy(&self, vk_vulkan: &VkVulkan, instance: &crate::wrappers::instance::RawInstance) -> Result<(), VkError> {
        vk_vulkan.khr_surface()?.vk_destroy_surface_khr(&instance.vk_handle, self.vk_handle);
        Ok(())
    }
}
