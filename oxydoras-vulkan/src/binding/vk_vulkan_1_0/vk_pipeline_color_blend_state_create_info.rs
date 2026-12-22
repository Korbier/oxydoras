use crate::binding::vk_vulkan_1_0::vk_constants::{VkInfoStructureType, VkLogicOp};
use crate::binding::vk_vulkan_1_0::vk_flags::VkPipelineColorBlendStateCreateFlags;
use crate::binding::vk_vulkan_1_0::vk_pipeline_color_blend_attachment_state::VkPipelineColorBlendAttachmentState;
use crate::binding::vk_vulkan_1_0::vk_types::VkBool32;
use std::ffi::c_void;

#[repr(C)]
#[derive(Debug)]
pub struct VkPipelineColorBlendStateCreateInfo {
    pub s_type: VkInfoStructureType,
    pub p_next: *const c_void,
    pub flags: VkPipelineColorBlendStateCreateFlags,
    pub logic_op_enable: VkBool32,
    pub logic_op: VkLogicOp,
    pub attachment_count: u32,
    pub p_attachments: *const VkPipelineColorBlendAttachmentState,
    pub blend_constants: [f32; 4],
}

impl Default for VkPipelineColorBlendStateCreateInfo {
    fn default() -> Self {
        VkPipelineColorBlendStateCreateInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_PIPELINE_COLOR_BLEND_STATE_CREATE_INFO,
            p_next: std::ptr::null(),
            flags: VkPipelineColorBlendStateCreateFlags::empty(),
            logic_op_enable: VkBool32::VK_FALSE,
            logic_op: VkLogicOp::VK_LOGIC_OP_COPY,
            attachment_count: u32::default(),
            p_attachments: std::ptr::null(),
            blend_constants: [0.0, 0.0, 0.0, 0.0],
        }
    }
}
