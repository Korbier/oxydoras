use crate::binding::vk_vulkan::VkVulkan;
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::binding::vk_vulkan_1_0::vk_descriptor_pool_create_info::VkDescriptorPoolCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_flags::VkDescriptorPoolCreateFlags;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_types::{VkDescriptorPoolSize};
use crate::errors::vk_error::VkError;
use crate::wrappers::device::Device;

#[derive(Debug, Default, Copy, Clone)]
pub struct DescriptorPool {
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
impl DescriptorPool {

    pub fn new(vk_vulkan: &VkVulkan, vk_device: &Device, max_sets: u32, pool_sizes: &[VkDescriptorPoolSize], enable_update_after_bind: bool) -> Result<Self, VkError> {

        let mut descriptor_pool = DescriptorPool {
            vk_handle: VkNonDispatchableHandle::default(),
        };

        let create_info = VkDescriptorPoolCreateInfo {
            flags : if enable_update_after_bind { VkDescriptorPoolCreateFlags::VK_DESCRIPTOR_POOL_CREATE_UPDATE_AFTER_BIND_BIT } else { VkDescriptorPoolCreateFlags::default() },
            max_sets,
            pool_size_count: pool_sizes.len() as _,
            p_pool_sizes: pool_sizes.as_ptr(),
            ..Default::default()
        };

        let result = vk_vulkan.vk_vulkan_1_0.vk_create_descriptor_pool(&vk_device.vk_handle, &create_info, &mut descriptor_pool.vk_handle);

        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        Ok(descriptor_pool)

    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle
    }

    pub fn destroy(&self, vk_vulkan: &VkVulkan, vk_device: &Device, ) {
        vk_vulkan.vk_vulkan_1_0.vk_destroy_descriptor_pool(&vk_device.vk_handle, self.vk_handle);
    }

}
