use crate::binding::vk_vulkan_1_0::vk_flags::VkMemoryPropertyFlags;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::errors::vk_error::VkError;
use crate::toolkit::context::device::Device;
use crate::wrappers::device_memory::{RawDeviceMemory, RawDeviceMemoryDescription};
use crate::wrappers::image::{RawImage, RawImageDescription};

/// Une image et sa mémoire.
///
/// `raw_image` est déclarée avant `raw_device_memory` : Rust détruit les champs dans cet ordre, donc l'image disparaît
/// avant sa mémoire.
#[derive(Debug)]
pub struct Image {
    raw_image: RawImage,
    raw_device_memory: RawDeviceMemory,
}

impl Image {
    pub fn new(device: &Device, image_description: &RawImageDescription) -> Result<Self, VkError> {
        let raw_image = RawImage::new(device.raw(), image_description)?;
        let raw_device_memory = Image::allocate(device, &raw_image)?;

        Ok(Self { raw_image, raw_device_memory })
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.raw_image.handle()
    }

    pub fn raw_image(&self) -> &RawImage {
        &self.raw_image
    }

    pub fn raw_device_memory(&self) -> &RawDeviceMemory {
        &self.raw_device_memory
    }
}

impl Image {
    fn allocate(device: &Device, raw_image: &RawImage) -> Result<RawDeviceMemory, VkError> {
        // Même choix que pour `Buffer` : le GPU voit les écritures du CPU sans `vkFlushMappedMemoryRanges`.
        let mut memory_properties = raw_image.memory_properties;
        if memory_properties.contains(VkMemoryPropertyFlags::VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT) {
            memory_properties |= VkMemoryPropertyFlags::VK_MEMORY_PROPERTY_HOST_COHERENT_BIT;
        }

        let requirements = &raw_image.memory_requirements;
        let memory_type_index = device.raw_physical_device().find_memory_type(requirements.memory_type_bits, memory_properties)?;
        let raw_device_memory = RawDeviceMemory::new(device.raw(), &RawDeviceMemoryDescription { size: requirements.size, memory_type_index })?;

        raw_image.bind(&raw_device_memory)?;

        Ok(raw_device_memory)
    }
}
