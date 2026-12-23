use std::path::Path;
use std::{fs, io};
use crate::binding::vk_vulkan_1_0::vk_flags::VkShaderStageFlags;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::errors::vk_error::VkError;
use crate::toolkit::context::device::Device;
use crate::wrappers::shader_module::{RawShaderModule, RawShaderModuleDescription};

/// Un shader lu depuis un fichier SPIR-V.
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

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.raw_shader_module.handle()
    }

    pub fn raw_shader_module(&self) -> &RawShaderModule {
        &self.raw_shader_module
    }
}

impl ShaderModule {
    /// Vulkan attend des mots de 32 bits, correctement alignés : un `Vec<u8>` ne le garantit pas.
    fn read_source(source_path: &Path) -> io::Result<Vec<u32>> {
        let bytes = fs::read(source_path)?;

        let (words, rest) = bytes.as_chunks::<4>();
        if !rest.is_empty() {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "la taille d'un fichier SPIR-V doit être un multiple de 4"));
        }

        Ok(words.iter().map(|word| u32::from_ne_bytes(*word)).collect())
    }
}
