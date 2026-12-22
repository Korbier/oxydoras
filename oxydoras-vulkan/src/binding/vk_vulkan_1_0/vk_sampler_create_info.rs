use std::ffi::c_void;
use crate::binding::vk_vulkan_1_0::vk_constants::{VkBorderColor, VkCompareOp, VkFilter, VkInfoStructureType, VkSamplerAddressMode, VkSamplerMipmapMode};
use crate::binding::vk_vulkan_1_0::vk_flags::{VkSamplerCreateFlags};
use crate::binding::vk_vulkan_1_0::vk_types::VkBool32;

#[repr(C)]
#[derive(Debug)]
pub struct VkSamplerCreateInfo {
    pub s_type: VkInfoStructureType,
    pub p_next: *const c_void,
    pub flags: VkSamplerCreateFlags,
    pub mag_filter: VkFilter,
    pub min_filter: VkFilter,
    pub mipmap_mode: VkSamplerMipmapMode,
    pub address_mode_u: VkSamplerAddressMode,
    pub address_mode_v: VkSamplerAddressMode,
    pub address_mode_w: VkSamplerAddressMode,
    pub mip_lod_bias: f32,
    pub anisotropy_enable: VkBool32,
    pub max_anisotropy: f32,
    pub compare_enable: VkBool32,
    pub compare_op: VkCompareOp,
    pub min_lod: f32,
    pub max_lod: f32,
    pub border_color: VkBorderColor,
    pub unnormalized_coordinates: VkBool32,
}

impl Default for VkSamplerCreateInfo {
    fn default() -> Self {
        VkSamplerCreateInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_SAMPLER_CREATE_INFO,
            p_next: std::ptr::null(),
            flags: VkSamplerCreateFlags::empty(),
            mag_filter: VkFilter::VK_FILTER_LINEAR,
            min_filter: VkFilter::VK_FILTER_LINEAR,
            mipmap_mode: VkSamplerMipmapMode::VK_SAMPLER_MIPMAP_MODE_LINEAR,
            address_mode_u: VkSamplerAddressMode::VK_SAMPLER_ADDRESS_MODE_REPEAT,
            address_mode_v: VkSamplerAddressMode::VK_SAMPLER_ADDRESS_MODE_REPEAT,
            address_mode_w: VkSamplerAddressMode::VK_SAMPLER_ADDRESS_MODE_REPEAT,
            mip_lod_bias: 0.0,
            anisotropy_enable: VkBool32::VK_FALSE,
            max_anisotropy: 1.0,
            compare_enable: VkBool32::VK_FALSE,
            compare_op: VkCompareOp::VK_COMPARE_OP_ALWAYS,
            min_lod: 0.0,
            max_lod: std::f32::MAX,
            border_color: VkBorderColor::VK_BORDER_COLOR_INT_OPAQUE_BLACK,
            unnormalized_coordinates: VkBool32::VK_FALSE,
        }
    }
}
