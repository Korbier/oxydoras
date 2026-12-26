use std::fmt::{Display, Formatter};
use std::io::Error;
use std::path::PathBuf;
use crate::binding::vk_load_error::VkLoadError;
use crate::binding::vk_vulkan_1_0::vk_constants::{VkDescriptorType, VkFormat, VkImageLayout, VkResult};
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

    AllocationReservedToGpu,

    BufferAlreadyBound,
    BufferNotMapped,
    BufferWriteOutOfBounds { offset: usize, write_size: usize, buffer_size: usize },
    BufferCopyOutOfBounds { offset: VkDeviceSize, copy_size: VkDeviceSize, buffer_size: VkDeviceSize },

    ImageAlreadyBound,
    ImageNoDefaultView,
    ImageNotReadyForCopy { layout: VkImageLayout },
    ImageCopyFormatNotSupported { format: VkFormat },
    ImageCopyOutOfBounds { reason: &'static str },
    ImageCopyMisaligned { reason: &'static str },

    DescriptorSetLayoutFlagsMismatch { binding_count: usize, flags_count: usize },
    DescriptorSetBindingNotFound { binding: u32 },
    DescriptorSetElementOutOfBounds { binding: u32, array_element: u32, descriptor_count: u32 },
    DescriptorSetTypeMismatch { binding: u32, descriptor_type: VkDescriptorType },
    DescriptorSetInvalidBufferRange { binding: u32, offset: VkDeviceSize, size: VkDeviceSize, buffer_size: VkDeviceSize },
    DescriptorPoolStillInUse,

    CommandPoolNoBufferCreated,

    PipelineBlendStatesMismatch { format_count: usize, blend_state_count: usize },

    ShaderModuleFileError { path: PathBuf, cause: Error },
    ShaderModuleInvalidSpirv,

    SwapChainNoSuitableSurfaceFormat,
    SwapChainZeroExtent,
    SwapChainAlreadyReplaced,

    TimestampsNotSupported,
    TimestampPoolFull { capacity: u32 },
}

impl Display for VkError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            VkError::Vulkan(result) => write!(f, "[Vulkan] {result:?}"),
            VkError::Load(error) => write!(f, "{error}"),
            VkError::PhysicalDeviceVersionTooOld { version } => write!(f, "[PhysicalDevice] ce GPU s'arrête à Vulkan {}.{}, le moteur demande 1.3", (version >> 22) & 0x7f, (version >> 12) & 0x3ff),
            VkError::PhysicalDeviceExtensionNotSupported { extension } => write!(f, "[PhysicalDevice] ce GPU ne propose pas l'extension {extension}"),
            VkError::PhysicalDeviceFeatureNotSupported { feature } => write!(f, "[PhysicalDevice] ce GPU ne propose pas l'option {feature}"),
            VkError::DeviceNotFound => write!(f, "[PhysicalDevice] aucun GPU compatible avec Vulkan"),
            VkError::DeviceGraphicQueueNotSupported => write!(f, "[PhysicalDevice] ce GPU n'a pas de queue pour dessiner"),
            VkError::DevicePresentQueueNotSupported => write!(f, "[PhysicalDevice] ce GPU ne sait pas présenter sur cette surface"),
            VkError::DeviceQueueFamilyNotRequested { family } => write!(f, "[Device] la famille de queues {family} n'a pas été demandée à la création du device"),
            VkError::DeviceNoSuitableMemoryType { type_filter, properties } => write!(f, "[Device] aucun type de mémoire ne convient : type_filter={type_filter:#010b} properties={properties:?}"),
            VkError::AllocationReservedToGpu => write!(f, "[Allocation] mémoire réservée au GPU : demander MemoryAccess::CpuWrite ou CpuRead pour que le CPU y accède"),
            VkError::MemoryInvalidOffset { offset, size, alignment, memory_size } => write!(f, "[DeviceMemory] offset={offset} n'est pas un multiple de {alignment}, ou {size} octets n'y tiennent pas (memory_size={memory_size})"),
            VkError::BufferAlreadyBound => write!(f, "[Buffer] déjà associé à une mémoire"),
            VkError::BufferNotMapped => write!(f, "[Buffer] pas mappé : appeler map() d'abord"),
            VkError::BufferWriteOutOfBounds { offset, write_size, buffer_size } => write!(f, "[Buffer] écriture hors du buffer : offset={offset} + write_size={write_size} > buffer_size={buffer_size}"),
            VkError::BufferCopyOutOfBounds { offset, copy_size, buffer_size } => write!(f, "[Buffer] copie hors du buffer : offset={offset} + copy_size={copy_size} > buffer_size={buffer_size}"),
            VkError::ImageAlreadyBound => write!(f, "[Image] déjà associée à une mémoire"),
            VkError::ImageNoDefaultView => write!(f, "[Image] pas de vue par défaut : cette image ne sert qu'à des copies"),
            VkError::ImageNotReadyForCopy { layout } => write!(f, "[Image] pas prête à recevoir une copie : layout {layout}, il faut TRANSFER_DST_OPTIMAL"),
            VkError::ImageCopyFormatNotSupported { format } => write!(f, "[Image] copie impossible : taille inconnue pour le format {}", format.name()),
            VkError::ImageCopyOutOfBounds { reason } => write!(f, "[Image] copie hors de l'image : {reason}"),
            VkError::ImageCopyMisaligned { reason } => write!(f, "[Image] copie mal alignée : {reason}"),
            VkError::DescriptorSetLayoutFlagsMismatch { binding_count, flags_count } => write!(f, "[DescriptorSetLayout] {flags_count} éléments dans binding_flags pour {binding_count} bindings"),
            VkError::DescriptorSetBindingNotFound { binding } => write!(f, "[DescriptorSet] le layout n'a pas de binding {binding}"),
            VkError::DescriptorSetElementOutOfBounds { binding, array_element, descriptor_count } => write!(f, "[DescriptorSet] pas d'élément {array_element} dans le binding {binding}, qui en a {descriptor_count}"),
            VkError::DescriptorSetTypeMismatch { binding, descriptor_type } => write!(f, "[DescriptorSet] la ressource ne convient pas au binding {binding}, de type {descriptor_type}"),
            VkError::DescriptorSetInvalidBufferRange { binding, offset, size, buffer_size } => write!(f, "[DescriptorSet] partie vide ou hors du buffer pour le binding {binding} : offset={offset}, size={size}, buffer_size={buffer_size}"),
            VkError::DescriptorPoolStillInUse => write!(f, "[DescriptorPool] il reste un descriptor set de ce pool : le laisser partir avant reset()"),
            VkError::CommandPoolNoBufferCreated => write!(f, "[CommandPool] aucun command buffer créé"),
            VkError::PipelineBlendStatesMismatch { format_count, blend_state_count } => write!(f, "[Pipeline] {blend_state_count} éléments dans color_blend_attachment_states pour {format_count} formats de couleur"),
            VkError::ShaderModuleFileError { path, .. } => write!(f, "[ShaderModule] lecture impossible : {}", path.display()),
            VkError::ShaderModuleInvalidSpirv => write!(f, "[ShaderModule] ce n'est pas du SPIR-V : compiler d'abord le shader, par exemple avec glslangValidator"),
            VkError::SwapChainNoSuitableSurfaceFormat => write!(f, "[SwapChain] aucun format de la surface ne convient"),
            VkError::SwapChainZeroExtent => write!(f, "[SwapChain] la surface est vide, la fenêtre est sans doute réduite"),
            VkError::SwapChainAlreadyReplaced => write!(f, "[SwapChain] l'ancien swapchain a déjà été remplacé"),
            VkError::TimestampsNotSupported => write!(f, "[TimestampPool] la queue graphique de ce GPU ne sait pas mesurer le temps"),
            VkError::TimestampPoolFull { capacity } => write!(f, "[TimestampPool] plus de place : les {capacity} timestamps sont déjà demandés"),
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
