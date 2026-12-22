use crate::binding::vk_vulkan_1_0::vk_constants::{
    VkFrontFace, VkInfoStructureType, VkPolygonMode,
};
use crate::binding::vk_vulkan_1_0::vk_flags::{
    VkCullModeFlags, VkPipelineRasterizationStateCreateFlags,
};
use crate::binding::vk_vulkan_1_0::vk_types::VkBool32;
use std::ffi::c_void;

#[repr(C)]
#[derive(Debug)]
pub struct VkPipelineRasterizationStateCreateInfo {
    pub s_type: VkInfoStructureType,
    pub p_next: *const c_void,
    pub flags: VkPipelineRasterizationStateCreateFlags,
    pub depth_clamp_enable: VkBool32,
    pub rasterizer_discard_enable: VkBool32,
    pub polygon_mode: VkPolygonMode,
    pub cull_mode: VkCullModeFlags,
    pub front_face: VkFrontFace,
    pub depth_bias_enable: VkBool32,
    pub depth_bias_constant_factor: f32,
    pub depth_bias_clamp: f32,
    pub depth_bias_slope_factor: f32,
    pub line_width: f32,
}

impl Default for VkPipelineRasterizationStateCreateInfo {
    fn default() -> Self {
        VkPipelineRasterizationStateCreateInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_PIPELINE_RASTERIZATION_STATE_CREATE_INFO,
            p_next: std::ptr::null(),
            flags: VkPipelineRasterizationStateCreateFlags::empty(),
            depth_clamp_enable: VkBool32::VK_FALSE,
            rasterizer_discard_enable: VkBool32::VK_FALSE,
            polygon_mode: VkPolygonMode::VK_POLYGON_MODE_FILL,
            cull_mode: VkCullModeFlags::VK_CULL_MODE_BACK_BIT,
            front_face: VkFrontFace::VK_FRONT_FACE_COUNTER_CLOCKWISE,
            depth_bias_enable: VkBool32::VK_FALSE,
            depth_bias_constant_factor: 0.0,
            depth_bias_clamp: 0.0,
            depth_bias_slope_factor: 0.0,
            line_width: 1.0,
        }
    }
}
