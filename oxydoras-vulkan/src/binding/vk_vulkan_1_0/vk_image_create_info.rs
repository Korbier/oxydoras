use crate::binding::vk_vulkan_1_0::vk_constants::{VkFormat, VkImageLayout, VkImageTiling, VkImageType, VkInfoStructureType};
use crate::binding::vk_vulkan_1_0::vk_flags::{VkImageCreateFlags, VkImageUsageFlags, VkSampleCountFlags};
use std::ffi::c_void;
use crate::binding::vk_extension::vk_khr_swapchain::vk_types::VkSharingMode;
use crate::binding::vk_vulkan_1_0::vk_types::VkExtent3D;

#[repr(C)]
#[derive(Debug)]
pub struct VkImageCreateInfo {
    pub s_type: VkInfoStructureType,
    pub p_next: *const c_void,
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
    pub queue_family_index_count: u32,
    pub p_queue_family_indices: *const u32,
    pub initial_layout: VkImageLayout,
}

impl Default for VkImageCreateInfo {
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
        }
    }
}