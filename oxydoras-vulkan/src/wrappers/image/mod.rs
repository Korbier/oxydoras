mod sampler;
mod view;

pub use sampler::{RawSampler, RawSamplerDescription};
pub use view::{RawImageView, RawImageViewDescription};

use std::fmt::Debug;
use std::ptr;
use std::sync::Arc;
use oxydoras_ext_vma::vma_functions::vmaCreateImage;
use oxydoras_ext_vma::vma_types::{VmaAllocation, VmaAllocationInfo};
use crate::binding::vk_vulkan_1_0::vk_constants::{VkFormat, VkImageTiling, VkImageType, VkResult};
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_flags::{VkImageCreateFlags, VkImageUsageFlags};
use crate::binding::vk_vulkan_1_0::vk_image_create_info::VkImageCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_types::{VkDeviceSize, VkExtent3D, VkMemoryRequirements};
use crate::errors::vk_error::VkError;
use crate::wrappers::{MemoryAccess, RawAllocation, RawAllocator, RawDevice, RawDeviceMemory};

#[derive(Debug, Clone, Copy)]
pub struct RawImageDescription {
    pub format: VkFormat,
    pub extent: VkExtent3D,
    pub usage: VkImageUsageFlags,
    /// Ne sert qu'à `with_allocator`. Avec `bind`, l'appelant choisit la mémoire.
    pub memory_access: MemoryAccess,
    pub tiling: VkImageTiling,
    pub layers: u32,
    pub create_flags: VkImageCreateFlags,
    pub mip_levels: u32,
}

impl Default for RawImageDescription {
    fn default() -> Self {
        Self {
            format: VkFormat::default(),
            extent: VkExtent3D::default(),
            usage: VkImageUsageFlags::default(),
            memory_access: MemoryAccess::default(),
            tiling: VkImageTiling::default(),
            layers: 1,
            create_flags: VkImageCreateFlags::default(),
            mip_levels: 1,
        }
    }
}

#[derive(Debug)]
pub struct RawImage {
    pub(crate) vk_handle: VkNonDispatchableHandle,
    pub(crate) device: Arc<RawDevice>,

    //Creation informations
    pub(crate) usage: VkImageUsageFlags,
    pub(crate) format: VkFormat,
    pub(crate) extent: VkExtent3D,
    pub(crate) layers: u32,
    pub(crate) mip_levels: u32,

    //Memory
    /// Une `RawDeviceMemory` ou une `RawAllocation`, à ne rendre qu'après `vkDestroyImage`.
    memory: Option<Arc<dyn Debug>>,
    pub(crate) memory_requirements: VkMemoryRequirements,
}

impl RawImage {
    pub fn new(device: &Arc<RawDevice>, image_description: &RawImageDescription) -> Result<Self, VkError> {
        let create_infos = RawImage::create_infos(image_description);

        let mut vk_handle = VkNonDispatchableHandle::default();
        // SAFETY: le device est valide, et la description ne contient que des données qui vivent jusqu'à la fin de l'appel.
        let result = unsafe { device.vulkan().v1_0().vk_create_image(&device.vk_handle, &create_infos, &mut vk_handle) };

        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        // SAFETY: le handle vient d'être créé, avec ce device.
        Ok(unsafe { RawImage::from_handle(device, vk_handle, image_description) })
    }

    /// Crée une image et sa mémoire. VMA la choisit selon l'usage et `memory_access`.
    ///
    /// L'image garde sa mémoire en vie. L'allocation renvoyée sert à la lire ou à y écrire.
    pub fn with_allocator(allocator: &Arc<RawAllocator>, image_description: &RawImageDescription) -> Result<(Self, Arc<RawAllocation>), VkError> {
        let create_infos = RawImage::create_infos(image_description);
        let allocation_create_info = RawAllocation::create_info(image_description.memory_access);

        let (mut vk_handle, mut vma_handle, mut info) = (0, VmaAllocation::null(), VmaAllocationInfo::default());
        // SAFETY: l'allocateur est valide, et les descriptions ne contiennent que des données qui vivent jusqu'à la fin de l'appel.
        VkResult::from(unsafe { vmaCreateImage(allocator.handle(), ptr::from_ref(&create_infos).cast(), &allocation_create_info, &mut vk_handle, &mut vma_handle, &mut info) }).into_result()?;

        // SAFETY: les deux handles viennent d'être créés, avec cet allocateur et son device. `memory` retient l'allocation jusqu'après la destruction dans `Drop`.
        let (mut raw_image, allocation) = unsafe { (RawImage::from_handle(allocator.device(), vk_handle.into(), image_description), Arc::new(RawAllocation::from_vma(allocator, vma_handle, &info, image_description.memory_access))) };
        raw_image.memory = Some(allocation.clone());
        Ok((raw_image, allocation))
    }

    /// # Safety
    /// `vk_handle` vient d'être créé avec `device` et cette description, et n'appartient à personne d'autre.
    unsafe fn from_handle(device: &Arc<RawDevice>, vk_handle: VkNonDispatchableHandle, image_description: &RawImageDescription) -> Self {
        let memory_requirements = RawImage::get_memory_requirements(device, vk_handle);

        Self {
            vk_handle,
            device: Arc::clone(device),
            usage: image_description.usage,
            format: image_description.format,
            extent: image_description.extent,
            layers: image_description.layers,
            mip_levels: image_description.mip_levels,
            memory: None,
            memory_requirements,
        }
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle
    }
}

impl Drop for RawImage {
    fn drop(&mut self) {
        // SAFETY: le handle vient de `new` ou de `with_allocator`, et `Drop` ne passe qu'une fois. Le GPU ne doit plus s'en servir : voir `wrappers`.
        unsafe { self.device.vulkan().v1_0().vk_destroy_image(&self.device.vk_handle, self.vk_handle) };
    }
}

//Public
impl RawImage {
    pub fn format(&self) -> VkFormat {
        self.format
    }

    pub fn extent(&self) -> VkExtent3D {
        self.extent
    }

    pub fn mip_levels(&self) -> u32 {
        self.mip_levels
    }

    pub fn layers(&self) -> u32 {
        self.layers
    }

    pub fn memory_requirements(&self) -> &VkMemoryRequirements {
        &self.memory_requirements
    }

    /// Associe l'image à la mémoire, à partir de `offset` (en octets), et la garde en vie autant que l'image. Vulkan n'autorise
    /// qu'un seul appel.
    ///
    /// Plusieurs ressources peuvent partager une mémoire : à l'appelant de vérifier qu'elles ne se chevauchent pas.
    pub fn bind(&mut self, memory: &Arc<RawDeviceMemory>, offset: VkDeviceSize) -> Result<(), VkError> {
        if self.memory.is_some() {
            return Err(VkError::ImageAlreadyBound);
        }
        memory.check_offset(offset, &self.memory_requirements)?;

        // SAFETY: l'image n'a pas encore de mémoire, et `offset` convient, vérifiés au-dessus. Le type de `memory` revient à l'appelant : voir `wrappers`.
        unsafe { self.device.vulkan().v1_0().vk_bind_image_memory(&self.device.vk_handle, self.vk_handle, memory.handle(), offset) }.into_result()?;
        self.memory = Some(memory.clone());
        Ok(())
    }
}

//Private
impl RawImage {
    fn create_infos(description: &RawImageDescription) -> VkImageCreateInfo<'static> {
        VkImageCreateInfo::default()
            .image_type(VkImageType::VK_IMAGE_TYPE_2D)
            .extent(description.extent)
            .format(description.format)
            .tiling(description.tiling)
            .usage(description.usage)
            .array_layers(description.layers)
            .flags(description.create_flags)
            .mip_levels(description.mip_levels)
    }

    fn get_memory_requirements(device: &RawDevice, vk_handle: VkNonDispatchableHandle) -> VkMemoryRequirements {
        let mut memory_requirements = VkMemoryRequirements::default();
        // SAFETY: le handle vient d'être créé, avec ce device.
        unsafe { device.vulkan().v1_0().vk_get_image_memory_requirements(&device.vk_handle, vk_handle, &mut memory_requirements) };
        memory_requirements
    }
}
