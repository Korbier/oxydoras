use crate::binding::vk_vulkan_1_0::vk_constants::{VkFrontFace, VkInfoStructureType, VkPolygonMode};
use crate::binding::vk_vulkan_1_0::vk_flags::{VkCullModeFlags, VkPipelineRasterizationStateCreateFlags};
use crate::binding::vk_vulkan_1_0::vk_types::VkBool32;
use std::ffi::c_void;

#[repr(C)]
#[derive(Debug)]
pub struct VkPipelineRasterizationStateCreateInfo {
    pub s_type: VkInfoStructureType,
    p_next: *const c_void,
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

impl VkPipelineRasterizationStateCreateInfo {
    pub fn flags(mut self, flags: VkPipelineRasterizationStateCreateFlags) -> Self {
        self.flags = flags;
        self
    }

    pub fn depth_clamp_enable(mut self, depth_clamp_enable: VkBool32) -> Self {
        self.depth_clamp_enable = depth_clamp_enable;
        self
    }

    pub fn rasterizer_discard_enable(mut self, rasterizer_discard_enable: VkBool32) -> Self {
        self.rasterizer_discard_enable = rasterizer_discard_enable;
        self
    }

    pub fn polygon_mode(mut self, polygon_mode: VkPolygonMode) -> Self {
        self.polygon_mode = polygon_mode;
        self
    }

    pub fn cull_mode(mut self, cull_mode: VkCullModeFlags) -> Self {
        self.cull_mode = cull_mode;
        self
    }

    pub fn front_face(mut self, front_face: VkFrontFace) -> Self {
        self.front_face = front_face;
        self
    }

    pub fn depth_bias_enable(mut self, depth_bias_enable: VkBool32) -> Self {
        self.depth_bias_enable = depth_bias_enable;
        self
    }

    pub fn depth_bias_constant_factor(mut self, depth_bias_constant_factor: f32) -> Self {
        self.depth_bias_constant_factor = depth_bias_constant_factor;
        self
    }

    pub fn depth_bias_clamp(mut self, depth_bias_clamp: f32) -> Self {
        self.depth_bias_clamp = depth_bias_clamp;
        self
    }

    pub fn depth_bias_slope_factor(mut self, depth_bias_slope_factor: f32) -> Self {
        self.depth_bias_slope_factor = depth_bias_slope_factor;
        self
    }

    pub fn line_width(mut self, line_width: f32) -> Self {
        self.line_width = line_width;
        self
    }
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
