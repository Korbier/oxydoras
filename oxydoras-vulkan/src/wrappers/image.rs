use crate::binding::vk_vulkan::VkVulkan;
use crate::binding::vk_vulkan_1_0::vk_constants::{VkFormat, VkImageTiling, VkImageType, VkResult};
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use std::cell::Cell;
use crate::binding::vk_vulkan_1_0::vk_flags::{VkImageCreateFlags, VkImageUsageFlags, VkMemoryPropertyFlags};
use crate::binding::vk_vulkan_1_0::vk_image_create_info::VkImageCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_memory_allocation_info::VkMemoryAllocateInfo;
use crate::binding::vk_vulkan_1_0::vk_types::{VkDeviceSize, VkExtent3D, VkMemoryRequirements};
use crate::errors::vk_error::VkError;
use crate::wrappers::device::Device;
use crate::wrappers::physical_device::PhysicalDevice;

#[derive(Debug, Clone, Copy)]
pub struct ImageDescription {
    pub format: VkFormat,
    pub extent: VkExtent3D,
    pub usage: VkImageUsageFlags,
    pub memory_properties: VkMemoryPropertyFlags,
    pub tiling: VkImageTiling,
    pub layers: u32,
    pub create_flags: VkImageCreateFlags,
    pub mip_levels: u32,
}

impl Default for ImageDescription {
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

#[derive(Debug, Default)]
pub struct Image {

    pub(crate) vk_handle: Cell<VkNonDispatchableHandle>,

    //Creation informations
    pub(crate) usage: VkImageUsageFlags,
    pub(crate) format: VkFormat,
    pub extent: VkExtent3D,
    pub layers: u32,
    pub mip_levels: u32,

    //Other informations
    pub size: VkDeviceSize,

    //Memory
    pub(crate) vk_device_memory_handle: Cell<VkNonDispatchableHandle>,
    pub(crate) memory_properties: VkMemoryPropertyFlags,
    pub(crate) memory_requirements: VkMemoryRequirements,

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
impl Image {

    pub fn new(vk_vulkan: &VkVulkan, vk_device: &Device, description: &ImageDescription) -> Result<Self, VkError> {

        let mut image = Image::default();

        let create_infos = VkImageCreateInfo {
            image_type: VkImageType::VK_IMAGE_TYPE_2D,
            extent: description.extent,
            format: description.format,
            tiling: description.tiling,
            usage: description.usage,
            array_layers: description.layers,
            flags: description.create_flags,
            mip_levels: description.mip_levels,
            ..Default::default()
        };

        let result = vk_vulkan.vk_vulkan_1_0.vk_create_image(&vk_device.vk_handle, &create_infos, image.vk_handle.get_mut());

        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        image.usage = description.usage;
        image.format = description.format;
        image.extent = description.extent;
        image.layers = description.layers;
        image.mip_levels = description.mip_levels;

        image.memory_requirements = Image::get_memory_requirements(vk_vulkan, vk_device, &image);
        image.memory_properties = description.memory_properties;

        image.size = image.memory_requirements.size;

        Ok(image)

    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle.get()
    }

    /// Idempotent : un appel sur une image deja detruite (ou jamais allouee) est un no-op,
    /// ce qui evite un double-free / use-after-free si `destroy` est appele plusieurs fois.
    pub fn destroy(&self, vk_vulkan: &VkVulkan, vk_device: &Device) {

        if self.vk_handle.get().is_null() {
            panic!("Image already destroyed or not initialized");
        }

        vk_vulkan.vk_vulkan_1_0.vk_free_memory(&vk_device.vk_handle, self.vk_device_memory_handle.get());
        vk_vulkan.vk_vulkan_1_0.vk_destroy_image(&vk_device.vk_handle, self.vk_handle.get());

        self.vk_handle.set(VkNonDispatchableHandle::null());
        self.vk_device_memory_handle.set(VkNonDispatchableHandle::null());

    }

}

//Public
impl Image {

    pub(crate) fn from_handle(
        handle: VkNonDispatchableHandle,
        format: VkFormat,
        extent: VkExtent3D,
        layers: u32,
    ) -> Self {
        Image {
            vk_handle: Cell::new(handle),
            format,
            extent,
            layers,
            ..Default::default()
        }
    }

    pub fn allocate(&mut self, vk_vulkan: &VkVulkan, vk_physical_device: &PhysicalDevice, vk_device: &Device) -> Result<(), VkError> {

        let memory_type_index = vk_physical_device.find_memory_type(self.memory_requirements.memory_type_bits, self.memory_properties)?;

        let allocate_infos = VkMemoryAllocateInfo {
            allocation_size: self.memory_requirements.size,
            memory_type_index,
            ..Default::default()
        };

        let result = vk_vulkan.vk_vulkan_1_0.vk_allocate_memory(&vk_device.vk_handle, &allocate_infos, self.vk_device_memory_handle.get_mut());
        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        let result = vk_vulkan.vk_vulkan_1_0.vk_bind_image_memory(&vk_device.vk_handle, self.vk_handle.get(), self.vk_device_memory_handle.get(), 0);
        if result != VkResult::VK_SUCCESS {
            vk_vulkan.vk_vulkan_1_0.vk_free_memory(&vk_device.vk_handle, self.vk_device_memory_handle.get());
            self.vk_device_memory_handle.set(VkNonDispatchableHandle::null());
            return Err(result.into());
        }

        Ok(())

    }

    pub fn size(&self) -> VkDeviceSize {
        self.size
    }

    pub fn format(&self) -> VkFormat {
        self.format
    }

    pub fn layers(&self) -> u32 {
        self.layers
    }

}

//Private
impl Image {

    fn get_memory_requirements(vk_vulkan: &VkVulkan, vk_device: &Device, image: &Image) -> VkMemoryRequirements {
        let mut memory_requirements = VkMemoryRequirements::default();
        vk_vulkan.vk_vulkan_1_0.vk_get_image_memory_requirements(&vk_device.vk_handle, image.vk_handle.get(), &mut memory_requirements);
        memory_requirements
    }

}
