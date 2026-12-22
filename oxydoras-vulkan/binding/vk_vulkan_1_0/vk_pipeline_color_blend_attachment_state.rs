use crate::binding::vk_vulkan_1_0::vk_constants::{VkBlendFactor, VkBlendOp};
use crate::binding::vk_vulkan_1_0::vk_flags::VkColorComponentFlags;
use crate::binding::vk_vulkan_1_0::vk_types::VkBool32;

#[repr(C)]
#[derive(Debug)]
pub struct VkPipelineColorBlendAttachmentState {
    pub blend_enable: VkBool32,
    pub src_color_blend_factor: VkBlendFactor,
    pub dst_color_blend_factor: VkBlendFactor,
    pub color_blend_op: VkBlendOp,
    pub src_alpha_blend_factor: VkBlendFactor,
    pub dst_alpha_blend_factor: VkBlendFactor,
    pub alpha_blend_op: VkBlendOp,
    pub color_write_mask: VkColorComponentFlags,
}

impl VkPipelineColorBlendAttachmentState {

    pub fn new(with_blending: bool) -> Self {
        if with_blending {
            Self::with_blending()
        } else {
            Self::default()
        }
    }

    pub fn with_blending() -> Self {
        VkPipelineColorBlendAttachmentState {
            blend_enable: VkBool32::VK_TRUE,
            src_color_blend_factor: VkBlendFactor::VK_BLEND_FACTOR_SRC_ALPHA,
            dst_color_blend_factor: VkBlendFactor::VK_BLEND_FACTOR_ONE_MINUS_SRC_ALPHA,
            ..Self::default()
        }
    }

}

impl Default for VkPipelineColorBlendAttachmentState {

    fn default() -> Self {
        VkPipelineColorBlendAttachmentState {
            blend_enable: VkBool32::VK_FALSE,
            color_blend_op: VkBlendOp::VK_BLEND_OP_ADD,
            alpha_blend_op: VkBlendOp::VK_BLEND_OP_ADD,
            src_color_blend_factor: VkBlendFactor::VK_BLEND_FACTOR_SRC_ALPHA,
            dst_color_blend_factor: VkBlendFactor::VK_BLEND_FACTOR_ONE_MINUS_SRC_ALPHA,
            src_alpha_blend_factor: VkBlendFactor::VK_BLEND_FACTOR_ONE,
            dst_alpha_blend_factor: VkBlendFactor::VK_BLEND_FACTOR_ZERO,
            color_write_mask: VkColorComponentFlags::VK_COLOR_COMPONENT_R_BIT
                | VkColorComponentFlags::VK_COLOR_COMPONENT_G_BIT
                | VkColorComponentFlags::VK_COLOR_COMPONENT_B_BIT
                | VkColorComponentFlags::VK_COLOR_COMPONENT_A_BIT,
        }
    }

}
