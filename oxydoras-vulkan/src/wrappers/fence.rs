use crate::binding::vk_vulkan::VkVulkan;
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::binding::vk_vulkan_1_0::vk_fence_create_info::VkFenceCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_flags::VkFenceCreateFlags;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_types::VkBool32;
use crate::errors::vk_error::VkError;
use crate::wrappers::device::Device;

#[derive(Debug, Default)]
pub struct Fence {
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
impl Fence {
    pub fn new(vk_vulkan: &VkVulkan, vk_device: &Device, signaled: bool) -> Result<Self, VkError> {

        let mut fence = Fence::default();
        let mut create_info = VkFenceCreateInfo::default();

        if signaled {
            create_info.flags = VkFenceCreateFlags::VK_FENCE_CREATE_SIGNALED_BIT;
        }

        let result = vk_vulkan.vk_vulkan_1_0.vk_create_fence(&vk_device.vk_handle, &create_info, &mut fence.vk_handle);

        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        Ok(fence)

    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle
    }

    pub fn destroy(&self, vk_vulkan: &VkVulkan, vk_device: &Device) {
        vk_vulkan.vk_vulkan_1_0.vk_destroy_fence(&vk_device.vk_handle, self.vk_handle);
    }
}

impl Fence {

    pub fn wait_for(&self, vk_vulkan: &VkVulkan, vk_device: &Device, wait_all: bool, timeout: u64) ->  Result<(), VkError> {
        vk_vulkan.vk_vulkan_1_0.vk_wait_for_fences(&vk_device.vk_handle, &[self.vk_handle], VkBool32::from_bool(wait_all), timeout).into_result()
    }

    pub fn reset(&self, vk_vulkan: &VkVulkan, vk_device: &Device) ->  Result<(), VkError> {
        vk_vulkan.vk_vulkan_1_0.vk_reset_fences(&vk_device.vk_handle, &[self.vk_handle]).into_result()
    }

}
