use crate::binding::vk_vulkan_1_0::vk_constants::{VkFormat, VkImageLayout, VkImageTiling, VkImageType, VkInfoStructureType};
use crate::binding::vk_vulkan_1_0::vk_flags::{VkImageCreateFlags, VkImageUsageFlags, VkSampleCountFlags};
use std::ffi::c_void;
use crate::binding::vk_extension::vk_khr_swapchain::vk_types::VkSharingMode;
use crate::binding::vk_vulkan_1_0::vk_types::VkExtent3D;
use std::marker::PhantomData;
use crate::binding::vk_chain::{VkExtends, chain_next};

#[repr(C)]
#[derive(Debug)]
pub struct VkImageCreateInfo<'a> {
    pub s_type: VkInfoStructureType,
    p_next: *const c_void,
    pub flags: VkImageCreateFlags,
    pub image_type: VkImageType,
    pub format: VkFormat,
    pub extent: VkExtent3D,
    pub mip_levels: u32,
    pub array_layers: u32,
    pub samples: VkSampleCountFlags,
    pub tiling: VkImageTiling,
    pub usage: VkImageUsageFlags,
    pub sharing_mode: VkSharingMode,
    queue_family_index_count: u32,
    p_queue_family_indices: *const u32,
    pub initial_layout: VkImageLayout,
    _marker: PhantomData<&'a ()>,
}

impl<'a> VkImageCreateInfo<'a> {
    pub fn flags(mut self, flags: VkImageCreateFlags) -> Self {
        self.flags = flags;
        self
    }

    pub fn image_type(mut self, image_type: VkImageType) -> Self {
        self.image_type = image_type;
        self
    }

    pub fn format(mut self, format: VkFormat) -> Self {
        self.format = format;
        self
    }

    pub fn extent(mut self, extent: VkExtent3D) -> Self {
        self.extent = extent;
        self
    }

    pub fn mip_levels(mut self, mip_levels: u32) -> Self {
        self.mip_levels = mip_levels;
        self
    }

    pub fn array_layers(mut self, array_layers: u32) -> Self {
        self.array_layers = array_layers;
        self
    }

    pub fn samples(mut self, samples: VkSampleCountFlags) -> Self {
        self.samples = samples;
        self
    }

    pub fn tiling(mut self, tiling: VkImageTiling) -> Self {
        self.tiling = tiling;
        self
    }

    pub fn usage(mut self, usage: VkImageUsageFlags) -> Self {
        self.usage = usage;
        self
    }

    pub fn sharing_mode(mut self, sharing_mode: VkSharingMode) -> Self {
        self.sharing_mode = sharing_mode;
        self
    }

    pub fn queue_family_indices(mut self, queue_family_indices: &'a [u32]) -> Self {
        self.queue_family_index_count = queue_family_indices.len() as _;
        self.p_queue_family_indices = queue_family_indices.as_ptr();
        self
    }

    pub fn initial_layout(mut self, initial_layout: VkImageLayout) -> Self {
        self.initial_layout = initial_layout;
        self
    }

    /// Ajoute une extension à la chaîne `p_next`.
    pub fn push_next<T: VkExtends<Self>>(mut self, next: &'a mut T) -> Self {
        self.p_next = chain_next::<Self, T>(self.p_next, next);
        self
    }
}

impl Default for VkImageCreateInfo<'_> {
    fn default() -> Self {
        VkImageCreateInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_IMAGE_CREATE_INFO,
            p_next: std::ptr::null(),
            flags: VkImageCreateFlags::empty(),
            image_type: VkImageType::VK_IMAGE_TYPE_2D,
            format: VkFormat::VK_FORMAT_R8G8B8A8_SRGB,
            extent: VkExtent3D::default(),
            mip_levels: 1,
            array_layers: 1,
            samples: VkSampleCountFlags::VK_SAMPLE_COUNT_1_BIT,
            tiling: VkImageTiling::VK_IMAGE_TILING_OPTIMAL,
            usage: VkImageUsageFlags::empty(),
            sharing_mode: VkSharingMode::VK_SHARING_MODE_EXCLUSIVE,
            queue_family_index_count: 0,
            p_queue_family_indices: std::ptr::null(),
            initial_layout: VkImageLayout::VK_IMAGE_LAYOUT_UNDEFINED,
            _marker: PhantomData,
        }
    }
}
