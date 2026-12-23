use std::sync::Arc;
use crate::binding::vk_vulkan_1_0::vk_flags::VkShaderStageFlags;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_shader_module_create_info::VkShaderModuleCreateInfo;
use crate::wrappers::device::RawDevice;
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::errors::vk_error::VkError;

#[derive(Debug, Default, Clone, Copy)]
pub struct RawShaderModuleDescription<'a> {
    pub stage: VkShaderStageFlags,

    /// Du SPIR-V, que Vulkan copie : il n'a pas besoin de vivre après l'appel.
    pub source: &'a [u32],
}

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
    pub fn new(device: &Arc<RawDevice>, description: &RawShaderModuleDescription) -> Result<Self, VkError> {
        let shader_module_create_info = VkShaderModuleCreateInfo::default().code(description.source);

        let mut vk_handle = VkNonDispatchableHandle::default();
        // SAFETY: le device est valide, et la description ne contient que des données qui vivent jusqu'à la fin de l'appel.
        let result = unsafe { device.vulkan().v1_0().vk_create_shader_module(&device.vk_handle, &shader_module_create_info, &mut vk_handle) };
        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        Ok(Self { vk_handle, device: Arc::clone(device), stage: description.stage })
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle
    }
}

impl Drop for RawShaderModule {
    fn drop(&mut self) {
        // SAFETY: le handle vient de `new`, et `Drop` ne passe qu'une fois. Le GPU ne doit plus s'en servir : voir `wrappers`.
        unsafe { self.device.vulkan().v1_0().vk_destroy_shader_module(&self.device.vk_handle, self.vk_handle) };
    }
}
