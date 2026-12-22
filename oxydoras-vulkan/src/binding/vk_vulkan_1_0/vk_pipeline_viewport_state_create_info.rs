use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_flags::VkPipelineViewportStateCreateFlags;
use crate::binding::vk_vulkan_1_0::vk_types::{VkExtent2D, VkOffset2D, VkRect2D, VkViewport};
use std::ffi::c_void;

#[repr(C)]
#[derive(Debug)]
pub struct VkPipelineViewportStateCreateInfo {
    pub s_type: VkInfoStructureType,
    pub p_next: *const c_void,
    pub flags: VkPipelineViewportStateCreateFlags,
    pub viewport_count: u32,
    pub p_viewports: *const VkViewport,
    pub scissor_count: u32,
    pub p_scissors: *const VkRect2D,
}

impl VkPipelineViewportStateCreateInfo {
    pub fn new(width: u32, height: u32) -> Self {
        VkPipelineViewportStateCreateInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_PIPELINE_VIEWPORT_STATE_CREATE_INFO,
            p_next: std::ptr::null(),
            flags: VkPipelineViewportStateCreateFlags::empty(),
            viewport_count: 1,
            p_viewports: &VkViewport::new(0.0, 0.0, width as f32, height as f32, 0.0, 1.0),
            scissor_count: 1,
            p_scissors: &VkRect2D {
                offset: VkOffset2D::new(0, 0),
                extent: VkExtent2D::new(width, height),
            },
        }
    }
}

impl Default for VkPipelineViewportStateCreateInfo {
    fn default() -> Self {
        VkPipelineViewportStateCreateInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_PIPELINE_VIEWPORT_STATE_CREATE_INFO,
            p_next: std::ptr::null(),
            flags: VkPipelineViewportStateCreateFlags::default(),
            viewport_count: 0,
            p_viewports: std::ptr::null(),
            scissor_count: 0,
            p_scissors: std::ptr::null(),
        }
    }
}
