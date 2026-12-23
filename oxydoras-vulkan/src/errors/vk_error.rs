use std::fmt::{Display, Formatter};
use std::io::Error;
use crate::binding::vk_load_error::VkLoadError;
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::binding::vk_vulkan_1_0::vk_flags::VkMemoryPropertyFlags;

#[derive(Debug)]
pub enum VkError {
    Vulkan(VkResult),
    Load(VkLoadError),

    SurfaceCreationError,

    PhysicalDeviceFeatureNotSupported { feature: String },

    DeviceNotFound,
    DeviceGraphicQueueNotSupported,
    DeviceComputeQueueNotSupported,
    DeviceTransferQueueNotSupported,
    DevicePresentQueueNotSupported,
    DeviceNoSuitableMemoryType { type_filter: u32, properties: VkMemoryPropertyFlags },

    BufferAlreadyBound,
    BufferNotMapped,
    BufferNotHostVisible,
    BufferWriteOutOfBounds { offset: usize, write_size: usize, buffer_size: usize },

    ImageAlreadyBound,

    CommandPoolNoBufferCreated,

    ShaderModuleFileError { cause: Error },

    SwapChainNoSuitableSurfaceFormat,
}

impl Display for VkError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            VkError::Vulkan(result) => write!(f, "VkResult = {:?}", result),
            VkError::Load(error) => write!(f, "{error}"),
            VkError::SurfaceCreationError => write!(f, "[Surface] Surface creation error"),
            VkError::PhysicalDeviceFeatureNotSupported { feature } => write!(f, "[PhysicalDevice] Feature not supported : {}", feature),
            VkError::DeviceNotFound => write!(f, "[PhysicalDevice] Device not found"),
            VkError::DeviceGraphicQueueNotSupported => write!(f, "[PhysicalDevice] Graphic queue not supported"),
            VkError::DeviceComputeQueueNotSupported => write!(f, "[PhysicalDevice] Compute queue not supported"),
            VkError::DeviceTransferQueueNotSupported => write!(f, "[PhysicalDevice] Transfer queue not supported "),
            VkError::DevicePresentQueueNotSupported => write!(f, "[PhysicalDevice] Present queue not supported"),
            VkError::DeviceNoSuitableMemoryType { type_filter, properties } => write!(f, "[Device] no suitable memory type found for type_filter={type_filter:#010b} properties={properties:?}"),
            VkError::BufferAlreadyBound => write!(f, "[Buffer] Already bound to a memory"),
            VkError::BufferNotMapped => write!(f, "[Buffer] Not mapped; call map() first"),
            VkError::BufferNotHostVisible => write!(f, "[Buffer] Memory is not HOST_VISIBLE, so it cannot be mapped"),
            VkError::BufferWriteOutOfBounds { offset, write_size, buffer_size } => write!(f, "[Buffer] Write out of bounds: offset={offset} + write_size={write_size} > buffer_size={buffer_size}"),
            VkError::ImageAlreadyBound => write!(f, "[Image] Already bound to a memory"),
            VkError::CommandPoolNoBufferCreated => write!(f, "[CommandPool] No buffer created"),
            VkError::ShaderModuleFileError { cause } => write!(f, "[ShaderModule] Error during shader module loading : {}", cause),
            VkError::SwapChainNoSuitableSurfaceFormat => write!(f, "[SwapChain] No suitable surface format found"),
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
    pub fn into_result(self) -> Result<(), VkError> {
        if self == Self::VK_SUCCESS { Ok(()) } else { Err(self.into()) }
    }
}

impl std::error::Error for VkError {}
