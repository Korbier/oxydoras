use std::ffi::c_void;
use crate::binding::vk_vulkan_1_0::vk_constants::{VkFormat, VkInfoStructureType};

#[repr(C)]
#[derive(Debug)]
pub struct VkPipelineRenderingCreateInfo {
    pub s_type: VkInfoStructureType,
    pub p_next: *const c_void,
    pub view_mask: u32,
    pub color_attachment_count: u32,
    pub p_color_attachment_formats: *const VkFormat,
    pub depth_attachment_format: VkFormat,
    pub stencil_attachment_format: VkFormat,
}

impl Default for VkPipelineRenderingCreateInfo {
    fn default() -> Self {
        VkPipelineRenderingCreateInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_PIPELINE_RENDERING_CREATE_INFO,
            p_next: std::ptr::null(),
            view_mask: 0,
            color_attachment_count: 0,
            p_color_attachment_formats: std::ptr::null(),
            depth_attachment_format: VkFormat::VK_FORMAT_UNDEFINED,
            stencil_attachment_format: VkFormat::VK_FORMAT_UNDEFINED,
        }
    }
}