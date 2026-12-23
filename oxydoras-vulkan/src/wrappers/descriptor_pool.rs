use std::sync::Arc;
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::binding::vk_vulkan_1_0::vk_descriptor_pool_create_info::VkDescriptorPoolCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_flags::VkDescriptorPoolCreateFlags;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_types::{VkDescriptorPoolSize};
use crate::errors::vk_error::VkError;
use crate::wrappers::device::RawDevice;

#[derive(Debug)]
pub struct RawDescriptorPool {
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
impl RawDescriptorPool {
    pub fn new(device: &Arc<RawDevice>, max_sets: u32, pool_sizes: &[VkDescriptorPoolSize], enable_update_after_bind: bool) -> Result<Self, VkError> {
        let create_info = VkDescriptorPoolCreateInfo::default()
            .flags(if enable_update_after_bind {
                VkDescriptorPoolCreateFlags::VK_DESCRIPTOR_POOL_CREATE_UPDATE_AFTER_BIND_BIT
            } else {
                VkDescriptorPoolCreateFlags::default()
            })
            .max_sets(max_sets)
            .pool_sizes(pool_sizes);

        let mut vk_handle = VkNonDispatchableHandle::default();
        // SAFETY: le device est valide, et la description ne contient que des données qui vivent jusqu'à la fin de l'appel.
        let result = unsafe { device.vulkan().v1_0().vk_create_descriptor_pool(&device.vk_handle, &create_info, &mut vk_handle) };
        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        Ok(Self { vk_handle, device: Arc::clone(device) })
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle
    }
}

impl Drop for RawDescriptorPool {
    fn drop(&mut self) {
        // SAFETY: le handle vient de `new`, et `Drop` ne passe qu'une fois. Le GPU ne doit plus s'en servir : voir `wrappers`.
        unsafe { self.device.vulkan().v1_0().vk_destroy_descriptor_pool(&self.device.vk_handle, self.vk_handle) };
    }
}
