use std::sync::Arc;
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::binding::vk_vulkan_1_0::vk_fence_create_info::VkFenceCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_flags::VkFenceCreateFlags;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_types::VkBool32;
use crate::errors::vk_error::VkError;
use crate::wrappers::device::RawDevice;

#[derive(Debug)]
pub struct RawFence {
    pub(crate) vk_handle: VkNonDispatchableHandle,
    device: Arc<RawDevice>,
}

/// Wrapper pattern
///
/// new(...)
///     Creates the Vulkan object.
///
/// handle()
///     Returns the underlying Vulkan handle.
impl RawFence {
    pub fn new(device: &Arc<RawDevice>, signaled: bool) -> Result<Self, VkError> {
        let create_info = VkFenceCreateInfo::default().flags(if signaled { VkFenceCreateFlags::VK_FENCE_CREATE_SIGNALED_BIT } else { VkFenceCreateFlags::empty() });

        let mut vk_handle = VkNonDispatchableHandle::default();
        let result = device.vulkan().v1_0().vk_create_fence(&device.vk_handle, &create_info, &mut vk_handle);
        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        Ok(Self { vk_handle, device: Arc::clone(device) })
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle
    }
}

impl Drop for RawFence {
    fn drop(&mut self) {
        self.device.vulkan().v1_0().vk_destroy_fence(&self.device.vk_handle, self.vk_handle);
    }
}

impl RawFence {
    pub fn wait_for(&self, wait_all: bool, timeout: u64) -> Result<(), VkError> {
        self.device.vulkan().v1_0().vk_wait_for_fences(&self.device.vk_handle, &[self.vk_handle], VkBool32::from_bool(wait_all), timeout).into_result()
    }

    pub fn reset(&self) -> Result<(), VkError> {
        self.device.vulkan().v1_0().vk_reset_fences(&self.device.vk_handle, &[self.vk_handle]).into_result()
    }
}
