use crate::binding::vk_vulkan::VkVulkan;
use crate::binding::vk_vulkan_1_0::vk_constants::{VkFormat, VkImageTiling, VkImageType, VkResult};
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use std::cell::Cell;
use crate::binding::vk_vulkan_1_0::vk_flags::{VkImageCreateFlags, VkImageUsageFlags, VkMemoryPropertyFlags};
use crate::binding::vk_vulkan_1_0::vk_image_create_info::VkImageCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_memory_allocation_info::VkMemoryAllocateInfo;
use crate::binding::vk_vulkan_1_0::vk_types::{VkDeviceSize, VkExtent3D, VkMemoryRequirements};
use crate::errors::vk_error::VkError;
use crate::wrappers::device::RawDevice;
use crate::wrappers::physical_device::RawPhysicalDevice;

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

#[derive(Debug, Default)]
pub struct RawImage {

    pub(crate) vk_handle: VkNonDispatchableHandle,

    //Creation informations
    pub(crate) usage: VkImageUsageFlags,
    pub(crate) format: VkFormat,
    pub extent: VkExtent3D,
    pub layers: u32,
    pub mip_levels: u32,

    //Other informations
    pub size: VkDeviceSize,

    //Memory
    pub(crate) memory_requirements: VkMemoryRequirements,
    pub(crate) memory_properties: VkMemoryPropertyFlags,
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
        let result = device.vulkan().v1_0().vk_create_image(&device.vk_handle, &create_infos, &mut vk_handle);

        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        let image = Self {
            vk_handle,
            device: Arc::clone(device),
            usage: image_description.usage,
            format: image_description.format,
            extent: image_description.extent,
            layers: image_description.layers,
            mip_levels: image_description.mip_levels,
            memory_requirements: RawImage::get_memory_requirements(device.vulkan(), device.vk_handle, &image),
            size: image.memory_requirements.size,
            memory_properties: image_description.memory_properties,
        };

        Ok(image)
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle.get()
    }

}

impl Drop for RawImage {
    fn drop(&mut self) {
        self.device.vulkan().v1_0().vk_destroy_image(&self.device.vk_handle, self.vk_handle.get());
    }
}

//Public
impl RawImage {
    #[expect(dead_code, reason = "servira aux images du swapchain (#119)")]
    pub(crate) fn from_handle(handle: VkNonDispatchableHandle, format: VkFormat, extent: VkExtent3D, layers: u32) -> Self {
        RawImage { vk_handle: Cell::new(handle), format, extent, layers, ..Default::default() }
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

    pub fn memory_requirements(&self) -> &VkMemoryRequirements {
        &self.memory_requirements
    }

    /// Associe l'image au début de `memory`, qui doit rester en vie autant que lui.
    pub fn bind(&self, memory: &RawDeviceMemory) -> Result<(), VkError> {
        self.device.vulkan().v1_0().vk_bind_image_memory(&self.device.vk_handle, self.vk_handle.get(), memory.handle(), 0).into_result()
    }

}

//Private
impl RawImage {
    fn get_memory_requirements(vk_vulkan: &VkVulkan, vk_device: &RawDevice, image: &RawImage) -> VkMemoryRequirements {
        let mut memory_requirements = VkMemoryRequirements::default();
        vk_vulkan.v1_0().vk_get_image_memory_requirements(&vk_device.vk_handle, image.vk_handle.get(), &mut memory_requirements);
        memory_requirements
    }
}
