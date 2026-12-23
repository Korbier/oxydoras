use std::fmt::{Display, Formatter};
use std::io::Error;
use crate::binding::vk_load_error::VkLoadError;
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::binding::vk_vulkan_1_0::vk_flags::VkMemoryPropertyFlags;
use crate::binding::vk_vulkan_1_0::vk_types::VkDeviceSize;

#[derive(Debug)]
pub enum VkError {
    Vulkan(VkResult),
    Load(VkLoadError),

    PhysicalDeviceVersionTooOld { version: u32 },
    PhysicalDeviceExtensionNotSupported { extension: String },
    PhysicalDeviceFeatureNotSupported { feature: &'static str },

    DeviceNotFound,
    DeviceGraphicQueueNotSupported,
    DevicePresentQueueNotSupported,
    DeviceQueueFamilyNotRequested { family: u32 },
    DeviceNoSuitableMemoryType { type_filter: u32, properties: VkMemoryPropertyFlags },

    MemoryInvalidOffset { offset: VkDeviceSize, size: VkDeviceSize, alignment: VkDeviceSize, memory_size: VkDeviceSize },

    BufferAlreadyBound,
    BufferNotMapped,
    BufferNotHostVisible,
    BufferWriteOutOfBounds { offset: usize, write_size: usize, buffer_size: usize },

    ImageAlreadyBound,
    ImageNoDefaultView,

    DescriptorSetLayoutFlagsMismatch { binding_count: usize, flags_count: usize },

    CommandPoolNoBufferCreated,

    ShaderModuleFileError { path: String, cause: Error },
    ShaderModuleInvalidSpirv,

    SwapChainNoSuitableSurfaceFormat,
    SwapChainZeroExtent,
    SwapChainAlreadyReplaced,
}

impl Display for VkError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            VkError::Vulkan(result) => write!(f, "VkResult = {:?}", result),
            VkError::Load(error) => write!(f, "{error}"),
            VkError::PhysicalDeviceVersionTooOld { version } => write!(f, "[PhysicalDevice] The GPU only supports Vulkan {}.{}, the engine needs 1.3", (version >> 22) & 0x7f, (version >> 12) & 0x3ff),
            VkError::PhysicalDeviceExtensionNotSupported { extension } => write!(f, "[PhysicalDevice] Extension not supported : {extension}"),
            VkError::PhysicalDeviceFeatureNotSupported { feature } => write!(f, "[PhysicalDevice] Feature not supported : {}", feature),
            VkError::DeviceNotFound => write!(f, "[PhysicalDevice] Device not found"),
            VkError::DeviceGraphicQueueNotSupported => write!(f, "[PhysicalDevice] Graphic queue not supported"),
            VkError::DevicePresentQueueNotSupported => write!(f, "[PhysicalDevice] Present queue not supported"),
            VkError::DeviceQueueFamilyNotRequested { family } => write!(f, "[Device] Queue family {family} was not requested when the device was created"),
            VkError::DeviceNoSuitableMemoryType { type_filter, properties } => write!(f, "[Device] no suitable memory type found for type_filter={type_filter:#010b} properties={properties:?}"),
            VkError::MemoryInvalidOffset { offset, size, alignment, memory_size } => write!(f, "[Memory] offset={offset} is not a multiple of {alignment}, or offset + {size} > memory_size={memory_size}"),
            VkError::BufferAlreadyBound => write!(f, "[Buffer] Already bound to a memory"),
            VkError::BufferNotMapped => write!(f, "[Buffer] Not mapped; call map() first"),
            VkError::BufferNotHostVisible => write!(f, "[Buffer] Memory is not HOST_VISIBLE, so it cannot be mapped"),
            VkError::BufferWriteOutOfBounds { offset, write_size, buffer_size } => write!(f, "[Buffer] Write out of bounds: offset={offset} + write_size={write_size} > buffer_size={buffer_size}"),
            VkError::ImageAlreadyBound => write!(f, "[Image] Already bound to a memory"),
            VkError::ImageNoDefaultView => write!(f, "[Image] No default view: the image is only used for copies"),
            VkError::DescriptorSetLayoutFlagsMismatch { binding_count, flags_count } => write!(f, "[DescriptorSetLayout] binding_flags has {flags_count} elements for {binding_count} bindings"),
            VkError::CommandPoolNoBufferCreated => write!(f, "[CommandPool] No buffer created"),
            VkError::ShaderModuleFileError { path, .. } => write!(f, "[ShaderModule] Error during shader module loading : {path}"),
            VkError::ShaderModuleInvalidSpirv => write!(f, "[ShaderModule] The source is not SPIR-V : compile the shader first, for example with glslangValidator"),
            VkError::SwapChainNoSuitableSurfaceFormat => write!(f, "[SwapChain] No suitable surface format found"),
            VkError::SwapChainZeroExtent => write!(f, "[SwapChain] The surface has no area, the window is probably minimized"),
            VkError::SwapChainAlreadyReplaced => write!(f, "[SwapChain] The old swapchain has already been replaced"),
        }
    }
}

impl From<VkResult> for VkError {
    fn from(value: VkResult) -> Self {
        VkError::Vulkan(value)
    }
}

impl From<VkLoadError> for VkError {
    fn from(value: VkLoadError) -> Self {
        VkError::Load(value)
    }
}

impl VkResult {
    /// Tout sauf `VK_SUCCESS` devient une erreur. Ne convient pas aux fonctions dont un code positif est une réponse
    /// normale, comme `VK_TIMEOUT` ou `VK_SUBOPTIMAL_KHR` : voir `RawFence::wait_for`.
    pub fn into_result(self) -> Result<(), VkError> {
        if self == Self::VK_SUCCESS { Ok(()) } else { Err(self.into()) }
    }
}

impl std::error::Error for VkError {
    /// L'erreur d'origine, absente du message : fichier introuvable, accès refusé...
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            // Le message est déjà celui de `error` : on passe directement à sa propre cause.
            VkError::Load(error) => error.source(),
            VkError::ShaderModuleFileError { cause, .. } => Some(cause),
            _ => None,
        }
    }
}
