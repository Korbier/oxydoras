use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_flags::{
    VkPipelineMultisampleStateCreateFlags, VkSampleCountFlags,
};
use crate::binding::vk_vulkan_1_0::vk_types::{VkBool32, VkSampleMask};
use std::ffi::c_void;

#[repr(C)]
#[derive(Debug)]
pub struct VkPipelineMultisampleCreateInfo {
    pub s_type: VkInfoStructureType,
    pub p_next: *const c_void,
    pub flags: VkPipelineMultisampleStateCreateFlags,
    pub rasterization_samples: VkSampleCountFlags,
    pub sample_shading_enable: VkBool32,
    pub min_sample_shading: f32,
    pub p_sample_mask: *const VkSampleMask,
    pub alpha_to_coverage_enable: VkBool32,
    pub alpha_to_one_enable: VkBool32,
}

impl Default for VkPipelineMultisampleCreateInfo {
    fn default() -> Self {
        VkPipelineMultisampleCreateInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_PIPELINE_MULTISAMPLE_STATE_CREATE_INFO,
            p_next: std::ptr::null(),
            flags: VkPipelineMultisampleStateCreateFlags::empty(),
            rasterization_samples: VkSampleCountFlags::VK_SAMPLE_COUNT_1_BIT,
            sample_shading_enable: VkBool32::VK_FALSE,
            min_sample_shading: 1.0,
            p_sample_mask: std::ptr::null(),
            alpha_to_coverage_enable: VkBool32::VK_FALSE,
            alpha_to_one_enable: VkBool32::VK_FALSE,
        }
    }
}
