use crate::binding::vk_vulkan::VkVulkan;
use crate::binding::vk_vulkan_1_0::vk_flags::VkShaderStageFlags;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_shader_module_create_info::VkShaderModuleCreateInfo;
use crate::wrappers::device::RawDevice;
use std::{fs, io};
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::errors::vk_error::VkError;

#[derive(Debug, Clone, Copy)]
pub struct RawShaderModuleDescription<'a> {
    pub source_path: &'a str,
    pub stage: VkShaderStageFlags,
}

#[derive(Debug, Default)]
pub struct RawShaderModule {
    pub(crate) vk_handle: VkNonDispatchableHandle,
    device: Arc<RawDevice>,
    
    pub(crate) source: Vec<u32>,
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
impl RawShaderModule {
    pub fn new(device: &Arc<RawDevice>, stage: VkShaderStageFlags, source: &[u32]) -> Result<Self, VkError> {
        
        // Vulkan attend des mots de 32 bits, correctement alignés : un `Vec<u8>` ne le garantit pas.
        let (words, rest) = source.as_chunks::<4>();
        if !rest.is_empty() {
            return Err(VkError::ShaderModuleFileError { cause: io::Error::new(io::ErrorKind::InvalidData, "la taille d'un fichier SPIR-V doit être un multiple de 4") });
        }
        
        let source: Vec<u32> = words.iter().map(|word| u32::from_ne_bytes(*word)).collect();
        let shader_module_create_info = VkShaderModuleCreateInfo::default().code(&source);

        let mut vk_handle = VkNonDispatchableHandle::default();
        let result = device.vulkan().v1_0().vk_create_shader_module(&device.vk_handle, &shader_module_create_info, &mut vk_handle);
        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        let shader_module = RawShaderModule {
            vk_handle,
            device: Arc::clone(device),
            source,
            stage,
        };

        Ok(shader_module)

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