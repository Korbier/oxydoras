use std::sync::Arc;
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_sampler_create_info::VkSamplerCreateInfo;
use crate::errors::vk_error::VkError;
use crate::wrappers::device::RawDevice;

#[derive(Debug)]
pub struct RawSampler {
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
impl RawSampler {
    pub fn new(device: &Arc<RawDevice>) -> Result<Self, VkError> {
        let create_infos = VkSamplerCreateInfo::default();
        let mut vk_handle = VkNonDispatchableHandle::default();
        let result = device.vulkan().v1_0().vk_create_sampler(&device.vk_handle, &create_infos, &mut vk_handle);
        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        Ok(Self { vk_handle, device: Arc::clone(device) })
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle
    }
}

impl Drop for RawSampler {
    fn drop(&mut self) {
        self.device.vulkan().v1_0().vk_destroy_sampler(&self.device.vk_handle, self.vk_handle);
    }
}
