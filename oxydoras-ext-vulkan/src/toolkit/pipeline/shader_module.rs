use std::path::Path;
use std::{fs, io};
use crate::binding::vk_vulkan_1_0::vk_flags::VkShaderStageFlags;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::errors::vk_error::VkError;
use crate::toolkit::context::device::Device;
use crate::wrappers::{RawShaderModule, RawShaderModuleDescription};

/// Un shader en SPIR-V, lu depuis un fichier ou déjà en mémoire.
#[derive(Debug)]
pub struct ShaderModule {
    raw_shader_module: RawShaderModule,
}

impl ShaderModule {
    pub fn new(device: &Device, stage: VkShaderStageFlags, source_path: impl AsRef<Path>) -> Result<Self, VkError> {
        let source_path = source_path.as_ref();
        let source = ShaderModule::read_source(source_path).map_err(|cause| VkError::ShaderModuleFileError { path: source_path.to_owned(), cause })?;
        let raw_shader_module = RawShaderModule::new(device.raw(), &RawShaderModuleDescription { stage, source: &source })?;

        Ok(Self { raw_shader_module })
    }

    /// `source` : le contenu d'un fichier SPIR-V.
    ///
    /// Renvoie `VkError::ShaderModuleInvalidSpirv` si ce n'en est pas un.
    pub fn from_bytes(device: &Device, stage: VkShaderStageFlags, source: &[u8]) -> Result<Self, VkError> {
        let source = ShaderModule::to_words(source).ok_or(VkError::ShaderModuleInvalidSpirv)?;
        Ok(Self { raw_shader_module: RawShaderModule::new(device.raw(), &RawShaderModuleDescription { stage, source: &source })? })
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.raw_shader_module.handle()
    }

    pub fn raw(&self) -> &RawShaderModule {
        &self.raw_shader_module
    }
}

impl ShaderModule {
    fn read_source(source_path: &Path) -> io::Result<Vec<u32>> {
        ShaderModule::to_words(&fs::read(source_path)?).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "la taille d'un fichier SPIR-V doit être un multiple de 4"))
    }

    /// Vulkan attend des mots de 32 bits, correctement alignés : des octets ne le garantissent pas. `None` si le dernier mot est incomplet.
    fn to_words(bytes: &[u8]) -> Option<Vec<u32>> {
        let (words, rest) = bytes.as_chunks::<4>();
        rest.is_empty().then(|| words.iter().map(|word| u32::from_ne_bytes(*word)).collect())
    }
}
