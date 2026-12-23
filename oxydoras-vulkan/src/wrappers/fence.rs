use crate::binding::vk_vulkan::VkVulkan;
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::binding::vk_vulkan_1_0::vk_fence_create_info::VkFenceCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_flags::VkFenceCreateFlags;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_types::VkBool32;
use crate::errors::vk_error::VkError;
use crate::wrappers::device::RawDevice;

#[derive(Debug, Default)]
pub struct RawFence {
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
impl RawFence {
    pub fn new(vk_vulkan: &VkVulkan, vk_device: &RawDevice, signaled: bool) -> Result<Self, VkError> {
        let mut fence = RawFence::default();
        let create_info = VkFenceCreateInfo::default().flags(if signaled { VkFenceCreateFlags::VK_FENCE_CREATE_SIGNALED_BIT } else { VkFenceCreateFlags::empty() });

        let result = vk_vulkan.v1_0().vk_create_fence(&vk_device.vk_handle, &create_info, &mut fence.vk_handle);

        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        Ok(fence)
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle
    }

    pub fn destroy(&self, vk_vulkan: &VkVulkan, vk_device: &RawDevice) {
        vk_vulkan.v1_0().vk_destroy_fence(&vk_device.vk_handle, self.vk_handle);
    }
}

impl RawFence {
    pub fn wait_for(&self, vk_vulkan: &VkVulkan, vk_device: &RawDevice, wait_all: bool, timeout: u64) -> Result<(), VkError> {
        vk_vulkan.v1_0().vk_wait_for_fences(&vk_device.vk_handle, &[self.vk_handle], VkBool32::from_bool(wait_all), timeout).into_result()
    }

    pub fn reset(&self, vk_vulkan: &VkVulkan, vk_device: &RawDevice) -> Result<(), VkError> {
        vk_vulkan.v1_0().vk_reset_fences(&vk_device.vk_handle, &[self.vk_handle]).into_result()
    }
}
