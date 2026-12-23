use std::sync::Arc;
use crate::binding::vk_vulkan_1_0::vk_flags::VkShaderStageFlags;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_shader_module_create_info::VkShaderModuleCreateInfo;
use crate::wrappers::device::RawDevice;
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::errors::vk_error::VkError;

/// Le premier mot de tout fichier SPIR-V, dans un en-tête de cinq mots.
const SPIRV_MAGIC: u32 = 0x0723_0203;
const SPIRV_HEADER_WORDS: usize = 5;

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

impl RawShaderModule {
    /// Renvoie `VkError::ShaderModuleInvalidSpirv` si `source` n'a pas l'en-tête du SPIR-V. Le reste n'est pas vérifié.
    pub fn new(device: &Arc<RawDevice>, description: &RawShaderModuleDescription) -> Result<Self, VkError> {
        // Vulkan ne vérifie rien : un autre contenu ferait planter le pilote, souvent plus tard, à la création du pipeline.
        if description.source.len() < SPIRV_HEADER_WORDS || description.source[0] != SPIRV_MAGIC {
            return Err(VkError::ShaderModuleInvalidSpirv);
        }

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
