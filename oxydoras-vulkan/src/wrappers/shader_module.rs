use std::sync::Arc;
use crate::binding::vk_vulkan_1_0::vk_flags::VkShaderStageFlags;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_shader_module_create_info::VkShaderModuleCreateInfo;
use crate::wrappers::device::RawDevice;
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::errors::vk_error::VkError;

#[derive(Debug)]
pub struct RawShaderModule {
    pub(crate) vk_handle: VkNonDispatchableHandle,
    device: Arc<RawDevice>,

    pub(crate) stage: VkShaderStageFlags,
}

/// Wrapper pattern
///
/// new(...)
///     Creates the Vulkan object.
///
/// handle()
///     Returns the underlying Vulkan handle.
impl RawShaderModule {
    /// `source` est du SPIR-V, que Vulkan copie : elle n'a pas besoin de vivre après l'appel.
    pub fn new(device: &Arc<RawDevice>, stage: VkShaderStageFlags, source: &[u32]) -> Result<Self, VkError> {
        let shader_module_create_info = VkShaderModuleCreateInfo::default().code(source);

        let mut vk_handle = VkNonDispatchableHandle::default();
        let result = device.vulkan().v1_0().vk_create_shader_module(&device.vk_handle, &shader_module_create_info, &mut vk_handle);
        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        Ok(Self { vk_handle, device: Arc::clone(device), stage })
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle
    }
}

impl Drop for RawShaderModule {
    fn drop(&mut self) {
        self.device.vulkan().v1_0().vk_destroy_shader_module(&self.device.vk_handle, self.vk_handle);
    }
}
