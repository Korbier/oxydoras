use crate::binding::vk_vulkan_1_0::vk_constants::{VkCompareOp, VkStencilOp};

#[repr(C)]
#[derive(Default, Debug)]
pub struct VkStencilOpState {
    pub fail_op: VkStencilOp,
    pub pass_op: VkStencilOp,
    pub depth_fail_op: VkStencilOp,
    pub compare_op: VkCompareOp,
    pub compare_mask: u32,
    pub write_mask: u32,
    pub reference: u32,
}
