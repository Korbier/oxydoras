use std::ffi::c_void;
use crate::binding::vk_vulkan_1_0::vk_constants::{VkBorderColor, VkCompareOp, VkFilter, VkInfoStructureType, VkSamplerAddressMode, VkSamplerMipmapMode};
use crate::binding::vk_vulkan_1_0::vk_flags::{VkSamplerCreateFlags};
use crate::binding::vk_vulkan_1_0::vk_types::VkBool32;
use std::marker::PhantomData;
use crate::binding::vk_chain::{VkExtends, chain_next};

#[repr(C)]
#[derive(Debug)]
pub struct VkSamplerCreateInfo<'a> {
    pub s_type: VkInfoStructureType,
    p_next: *const c_void,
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
    _marker: PhantomData<&'a ()>,
}

impl<'a> VkSamplerCreateInfo<'a> {
    pub fn flags(mut self, flags: VkSamplerCreateFlags) -> Self {
        self.flags = flags;
        self
    }

    pub fn mag_filter(mut self, mag_filter: VkFilter) -> Self {
        self.mag_filter = mag_filter;
        self
    }

    pub fn min_filter(mut self, min_filter: VkFilter) -> Self {
        self.min_filter = min_filter;
        self
    }

    pub fn mipmap_mode(mut self, mipmap_mode: VkSamplerMipmapMode) -> Self {
        self.mipmap_mode = mipmap_mode;
        self
    }

    pub fn address_mode_u(mut self, address_mode_u: VkSamplerAddressMode) -> Self {
        self.address_mode_u = address_mode_u;
        self
    }

    pub fn address_mode_v(mut self, address_mode_v: VkSamplerAddressMode) -> Self {
        self.address_mode_v = address_mode_v;
        self
    }

    pub fn address_mode_w(mut self, address_mode_w: VkSamplerAddressMode) -> Self {
        self.address_mode_w = address_mode_w;
        self
    }

    pub fn mip_lod_bias(mut self, mip_lod_bias: f32) -> Self {
        self.mip_lod_bias = mip_lod_bias;
        self
    }

    pub fn anisotropy_enable(mut self, anisotropy_enable: VkBool32) -> Self {
        self.anisotropy_enable = anisotropy_enable;
        self
    }

    pub fn max_anisotropy(mut self, max_anisotropy: f32) -> Self {
        self.max_anisotropy = max_anisotropy;
        self
    }

    pub fn compare_enable(mut self, compare_enable: VkBool32) -> Self {
        self.compare_enable = compare_enable;
        self
    }

    pub fn compare_op(mut self, compare_op: VkCompareOp) -> Self {
        self.compare_op = compare_op;
        self
    }

    pub fn min_lod(mut self, min_lod: f32) -> Self {
        self.min_lod = min_lod;
        self
    }

    pub fn max_lod(mut self, max_lod: f32) -> Self {
        self.max_lod = max_lod;
        self
    }

    pub fn border_color(mut self, border_color: VkBorderColor) -> Self {
        self.border_color = border_color;
        self
    }

    pub fn unnormalized_coordinates(mut self, unnormalized_coordinates: VkBool32) -> Self {
        self.unnormalized_coordinates = unnormalized_coordinates;
        self
    }

    /// Ajoute une extension à la chaîne `p_next`.
    pub fn push_next<T: VkExtends<Self>>(mut self, next: &'a mut T) -> Self {
        self.p_next = chain_next::<Self, T>(self.p_next, next);
        self
    }
}

impl Default for VkSamplerCreateInfo<'_> {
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
            max_lod: f32::MAX,
            border_color: VkBorderColor::VK_BORDER_COLOR_INT_OPAQUE_BLACK,
            unnormalized_coordinates: VkBool32::VK_FALSE,
            _marker: PhantomData,
        }
    }
}
