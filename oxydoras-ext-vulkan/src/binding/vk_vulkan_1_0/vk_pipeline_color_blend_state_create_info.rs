use crate::binding::vk_vulkan_1_0::vk_constants::{VkInfoStructureType, VkLogicOp};
use crate::binding::vk_vulkan_1_0::vk_flags::VkPipelineColorBlendStateCreateFlags;
use crate::binding::vk_vulkan_1_0::vk_pipeline_color_blend_attachment_state::VkPipelineColorBlendAttachmentState;
use crate::binding::vk_vulkan_1_0::vk_types::VkBool32;
use std::ffi::c_void;
use std::marker::PhantomData;
use crate::binding::vk_chain::{VkExtends, chain_next};

#[repr(C)]
#[derive(Debug)]
pub struct VkPipelineColorBlendStateCreateInfo<'a> {
    pub s_type: VkInfoStructureType,
    p_next: *const c_void,
    pub flags: VkPipelineColorBlendStateCreateFlags,
    pub logic_op_enable: VkBool32,
    pub logic_op: VkLogicOp,
    attachment_count: u32,
    p_attachments: *const VkPipelineColorBlendAttachmentState,
    pub blend_constants: [f32; 4],
    _marker: PhantomData<&'a ()>,
}

impl<'a> VkPipelineColorBlendStateCreateInfo<'a> {
    pub fn flags(mut self, flags: VkPipelineColorBlendStateCreateFlags) -> Self {
        self.flags = flags;
        self
    }

    pub fn logic_op_enable(mut self, logic_op_enable: VkBool32) -> Self {
        self.logic_op_enable = logic_op_enable;
        self
    }

    pub fn logic_op(mut self, logic_op: VkLogicOp) -> Self {
        self.logic_op = logic_op;
        self
    }

    pub fn attachments(mut self, attachments: &'a [VkPipelineColorBlendAttachmentState]) -> Self {
        self.attachment_count = attachments.len() as _;
        self.p_attachments = attachments.as_ptr();
        self
    }

    pub fn blend_constants(mut self, blend_constants: [f32; 4]) -> Self {
        self.blend_constants = blend_constants;
        self
    }

    /// Ajoute une extension à la chaîne `p_next`.
    pub fn push_next<T: VkExtends<Self>>(mut self, next: &'a mut T) -> Self {
        self.p_next = chain_next::<Self, T>(self.p_next, next);
        self
    }
}

impl Default for VkPipelineColorBlendStateCreateInfo<'_> {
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
            _marker: PhantomData,
        }
    }
}
