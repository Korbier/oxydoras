use crate::binding::vk_vulkan::VkVulkan;
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_semaphore_create_info::VkSemaphoreCreateInfo;
use crate::errors::vk_error::VkError;
use crate::wrappers::device::Device;

#[derive(Debug, Default)]
pub struct Semaphore {
    pub(crate) vk_handle: VkNonDispatchableHandle,
}

/// Wrapper pattern
///
/// new(...)
///     Creates the Vulkan object.
///
/// handle()
///     Returns the underlying Vulkan handle.
///
/// destroy(...)
///     Releases the Vulkan resource.
impl Semaphore {

    pub fn new(vk_vulkan: &VkVulkan, vk_device: &Device,) -> Result<Self, VkError> {

        let mut semaphore = Semaphore::default();
        let create_info = VkSemaphoreCreateInfo::default();

        let result = vk_vulkan.vk_vulkan_1_0.vk_create_semaphore(&vk_device.vk_handle, &create_info, &mut semaphore.vk_handle);

        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        Ok(semaphore)

    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle
    }

    pub fn destroy(&self, vk_vulkan: &VkVulkan, vk_device: &Device) {
        vk_vulkan.vk_vulkan_1_0.vk_destroy_semaphore(&vk_device.vk_handle, self.vk_handle);
    }

}
