use crate::binding::vk_vulkan::VkVulkan;
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_sampler_create_info::VkSamplerCreateInfo;
use crate::errors::vk_error::VkError;
use crate::wrappers::device::RawDevice;

#[derive(Debug, Default)]
pub struct RawSampler {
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
impl RawSampler {
    pub fn new(vk_vulkan: &VkVulkan, vk_device: &RawDevice) -> Result<Self, VkError> {
        let mut sampler = RawSampler::default();

        let create_infos = VkSamplerCreateInfo::default();
        let result = vk_vulkan.v1_0().vk_create_sampler(&vk_device.vk_handle, &create_infos, &mut sampler.vk_handle);

        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        Ok(sampler)
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle
    }

    pub fn destroy(&self, vk_vulkan: &VkVulkan, vk_device: &RawDevice) {
        vk_vulkan.v1_0().vk_destroy_sampler(&vk_device.vk_handle, self.vk_handle);
    }
}
