use crate::binding::vk_vulkan_1_0::vk_constants::{
    VkComponentSwizzle, VkFormat, VkImageViewType, VkInfoStructureType,
};
use crate::binding::vk_vulkan_1_0::vk_flags::{VkImageAspectFlags, VkImageViewCreateFlags};
use std::ffi::c_void;

#[repr(C)]
#[derive(Debug)]
pub struct VkImageViewCreateInfo {
    pub s_type: VkInfoStructureType,
    pub p_next: *const c_void,
    pub flags: VkImageViewCreateFlags,
    pub image:  *const u64,
    pub view_type: VkImageViewType,
    pub format: VkFormat,
    pub components: VkComponentMapping,
    pub subresource_range: VkImageSubresourceRange,
}

impl Default for VkImageViewCreateInfo {
    fn default() -> Self {
        VkImageViewCreateInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_IMAGE_VIEW_CREATE_INFO,
            p_next: std::ptr::null(),
            flags: VkImageViewCreateFlags::empty(),
            image: std::ptr::null(),
            view_type: VkImageViewType::VK_IMAGE_VIEW_TYPE_2D,
            format: VkFormat::VK_FORMAT_UNDEFINED,
            components: VkComponentMapping::default(),
            subresource_range: VkImageSubresourceRange::default(),
        }
    }
}

#[repr(C)]
#[derive(Debug)]
pub struct VkComponentMapping {
    pub r: VkComponentSwizzle,
    pub g: VkComponentSwizzle,
    pub b: VkComponentSwizzle,
    pub a: VkComponentSwizzle,
}

impl Default for VkComponentMapping {
    fn default() -> Self {
        VkComponentMapping {
            r: VkComponentSwizzle::VK_COMPONENT_SWIZZLE_IDENTITY,
            g: VkComponentSwizzle::VK_COMPONENT_SWIZZLE_IDENTITY,
            b: VkComponentSwizzle::VK_COMPONENT_SWIZZLE_IDENTITY,
            a: VkComponentSwizzle::VK_COMPONENT_SWIZZLE_IDENTITY,
        }
    }
}

#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct VkImageSubresourceRange {
    pub aspect_mask: VkImageAspectFlags,
    pub base_mip_level: u32,
    pub level_count: u32,
    pub base_array_layer: u32,
    pub layer_count: u32,
}

impl Default for VkImageSubresourceRange {
    fn default() -> Self {
        VkImageSubresourceRange {
            aspect_mask: VkImageAspectFlags::empty(),
            base_mip_level: 0,
            level_count: 1,
            base_array_layer: 0,
            layer_count: 1,
        }
    }
}
