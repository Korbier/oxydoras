use crate::binding::vk_vulkan::VkVulkan;
use crate::binding::vk_vulkan_1_0::vk_flags::VkShaderStageFlags;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_shader_module_create_info::VkShaderModuleCreateInfo;
use crate::wrappers::device::Device;
use std::{fs};
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::errors::vk_error::VkError;

#[derive(Debug, Clone, Copy)]
pub struct ShaderModuleDescription<'a> {
    pub source_path: &'a str,
    pub stage: VkShaderStageFlags
}

#[derive(Debug, Default)]
pub struct VkShaderModule {
    pub(crate) vk_handle: VkNonDispatchableHandle,
    pub(crate) source: Vec<u8>,
    pub(crate) stage: VkShaderStageFlags,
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
impl VkShaderModule {

    pub fn new(vk_vulkan: &VkVulkan, device: &Device, description: ShaderModuleDescription,) -> Result<Self, VkError> {

        let mut shader_module = VkShaderModule::default();

        let source = fs::read(description.source_path).map_err(|err| VkError::ShaderModuleFileError{cause: err})?;

        let shader_module_create_info = VkShaderModuleCreateInfo {
            code_size: source.len(),
            p_code: source.as_ptr() as *const u32,
            ..Default::default()
        };

        let result = vk_vulkan.vk_vulkan_1_0.vk_create_shader_module(&device.vk_handle, &shader_module_create_info, &mut shader_module.vk_handle,);
        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        shader_module.source = source;
        shader_module.stage = description.stage;

        Ok(shader_module)

    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle
    }

    pub fn destroy(&self, vk_vulkan: &VkVulkan, device: &Device) {
        vk_vulkan
            .vk_vulkan_1_0
            .vk_destroy_shader_module(&device.vk_handle, self.vk_handle);
    }

}
