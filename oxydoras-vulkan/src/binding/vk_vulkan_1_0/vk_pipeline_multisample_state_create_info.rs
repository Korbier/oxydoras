use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_flags::{VkPipelineMultisampleStateCreateFlags, VkSampleCountFlags};
use crate::binding::vk_vulkan_1_0::vk_types::{VkBool32, VkSampleMask};
use std::ffi::c_void;
use std::marker::PhantomData;
use crate::binding::vk_chain::{VkExtends, chain_next};

#[repr(C)]
#[derive(Debug)]
pub struct VkPipelineMultisampleStateCreateInfo<'a> {
    pub s_type: VkInfoStructureType,
    p_next: *const c_void,
    pub flags: VkPipelineMultisampleStateCreateFlags,
    pub rasterization_samples: VkSampleCountFlags,
    pub sample_shading_enable: VkBool32,
    pub min_sample_shading: f32,
    p_sample_mask: *const VkSampleMask,
    pub alpha_to_coverage_enable: VkBool32,
    pub alpha_to_one_enable: VkBool32,
    _marker: PhantomData<&'a ()>,
}

impl<'a> VkPipelineMultisampleStateCreateInfo<'a> {
    pub fn flags(mut self, flags: VkPipelineMultisampleStateCreateFlags) -> Self {
        self.flags = flags;
        self
    }

    pub fn rasterization_samples(mut self, rasterization_samples: VkSampleCountFlags) -> Self {
        self.rasterization_samples = rasterization_samples;
        self
    }

    pub fn sample_shading_enable(mut self, sample_shading_enable: VkBool32) -> Self {
        self.sample_shading_enable = sample_shading_enable;
        self
    }

    pub fn min_sample_shading(mut self, min_sample_shading: f32) -> Self {
        self.min_sample_shading = min_sample_shading;
        self
    }

    /// Un bit par échantillon. Les deux mots couvrent le maximum de Vulkan, 64 échantillons.
    pub fn sample_mask(mut self, sample_mask: &'a [VkSampleMask; 2]) -> Self {
        self.p_sample_mask = sample_mask.as_ptr();
        self
    }

    pub fn alpha_to_coverage_enable(mut self, alpha_to_coverage_enable: VkBool32) -> Self {
        self.alpha_to_coverage_enable = alpha_to_coverage_enable;
        self
    }

    pub fn alpha_to_one_enable(mut self, alpha_to_one_enable: VkBool32) -> Self {
        self.alpha_to_one_enable = alpha_to_one_enable;
        self
    }

    /// Ajoute une extension à la chaîne `p_next`.
    pub fn push_next<T: VkExtends<Self>>(mut self, next: &'a mut T) -> Self {
        self.p_next = chain_next::<Self, T>(self.p_next, next);
        self
    }
}

impl Default for VkPipelineMultisampleStateCreateInfo<'_> {
    fn default() -> Self {
        VkPipelineMultisampleStateCreateInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_PIPELINE_MULTISAMPLE_STATE_CREATE_INFO,
            p_next: std::ptr::null(),
            flags: VkPipelineMultisampleStateCreateFlags::empty(),
            rasterization_samples: VkSampleCountFlags::VK_SAMPLE_COUNT_1_BIT,
            sample_shading_enable: VkBool32::VK_FALSE,
            min_sample_shading: 1.0,
            p_sample_mask: std::ptr::null(),
            alpha_to_coverage_enable: VkBool32::VK_FALSE,
            alpha_to_one_enable: VkBool32::VK_FALSE,
            _marker: PhantomData,
        }
    }
}
