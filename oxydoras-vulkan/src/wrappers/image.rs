use std::fmt::Debug;
use std::sync::Arc;
use crate::binding::vk_vulkan_1_0::vk_constants::{VkFormat, VkImageTiling, VkImageType, VkResult};
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_flags::{VkImageCreateFlags, VkImageUsageFlags, VkMemoryPropertyFlags};
use crate::binding::vk_vulkan_1_0::vk_image_create_info::VkImageCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_types::{VkDeviceSize, VkExtent3D, VkMemoryRequirements};
use crate::errors::vk_error::VkError;
use crate::wrappers::allocation::{AllocationTarget, RawAllocation};
use crate::wrappers::allocator::RawAllocator;
use crate::wrappers::device::RawDevice;
use crate::wrappers::device_memory::RawDeviceMemory;

#[derive(Debug, Clone, Copy)]
pub struct RawImageDescription {
    pub format: VkFormat,
    pub extent: VkExtent3D,
    pub usage: VkImageUsageFlags,
    pub memory_properties: VkMemoryPropertyFlags,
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
            memory_properties: VkMemoryPropertyFlags::default(),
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
    pub(crate) memory_properties: VkMemoryPropertyFlags,
}

impl RawImage {
    pub fn new(device: &Arc<RawDevice>, image_description: &RawImageDescription) -> Result<Self, VkError> {
        let create_infos = VkImageCreateInfo::default()
            .image_type(VkImageType::VK_IMAGE_TYPE_2D)
            .extent(image_description.extent)
            .format(image_description.format)
            .tiling(image_description.tiling)
            .usage(image_description.usage)
            .array_layers(image_description.layers)
            .flags(image_description.create_flags)
            .mip_levels(image_description.mip_levels);

        let mut vk_handle = VkNonDispatchableHandle::default();
        // SAFETY: le device est valide, et la description ne contient que des données qui vivent jusqu'à la fin de l'appel.
        let result = unsafe { device.vulkan().v1_0().vk_create_image(&device.vk_handle, &create_infos, &mut vk_handle) };

        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        let memory_requirements = RawImage::get_memory_requirements(device, vk_handle);

        Ok(Self {
            vk_handle,
            device: Arc::clone(device),
            usage: image_description.usage,
            format: image_description.format,
            extent: image_description.extent,
            layers: image_description.layers,
            mip_levels: image_description.mip_levels,
            memory: None,
            memory_requirements,
            memory_properties: image_description.memory_properties,
        })
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle
    }
}

impl Drop for RawImage {
    fn drop(&mut self) {
        // SAFETY: le handle vient de `new`, et `Drop` ne passe qu'une fois. Le GPU ne doit plus s'en servir : voir `wrappers`.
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

    /// Demande à `allocator` une portion de mémoire qui a les propriétés de la description, et l'associe à l'image. Vulkan n'autorise
    /// qu'un seul appel, à `allocate` ou à `bind`.
    ///
    /// L'image garde la portion en vie. La valeur renvoyée sert à la lire ou à y écrire.
    pub fn allocate(&mut self, allocator: &Arc<RawAllocator>) -> Result<Arc<RawAllocation>, VkError> {
        if self.memory.is_some() {
            return Err(VkError::ImageAlreadyBound);
        }

        // SAFETY: le handle est valide, et n'a pas encore de mémoire, vérifié au-dessus. `memory` retient l'allocation jusqu'après la destruction dans `Drop`.
        let allocation = Arc::new(unsafe { RawAllocation::new(allocator, AllocationTarget::Image(self.vk_handle), &self.memory_requirements, self.memory_properties) }?);
        self.memory = Some(allocation.clone());
        Ok(allocation)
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
    fn get_memory_requirements(device: &RawDevice, vk_handle: VkNonDispatchableHandle) -> VkMemoryRequirements {
        let mut memory_requirements = VkMemoryRequirements::default();
        // SAFETY: le handle vient d'être créé, avec ce device.
        unsafe { device.vulkan().v1_0().vk_get_image_memory_requirements(&device.vk_handle, vk_handle, &mut memory_requirements) };
        memory_requirements
    }
}
