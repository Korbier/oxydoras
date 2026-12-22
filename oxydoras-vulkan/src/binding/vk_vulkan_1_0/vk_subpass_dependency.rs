use crate::binding::vk_vulkan_1_0::vk_flags::{
    VkAccessFlags, VkDependencyFlagBits, VkPipelineStageFlags,
};

#[repr(C)]
#[derive(Debug)]
pub struct VkSubpassDependency {
    pub src_subpass: u32,
    pub dst_subpass: u32,
    pub src_stage_mask: VkPipelineStageFlags,
    pub dst_stage_mask: VkPipelineStageFlags,
    pub src_access_mask: VkAccessFlags,
    pub dst_access_mask: VkAccessFlags,
    pub dependency_flags: VkDependencyFlagBits,
}

impl Default for VkSubpassDependency {
    fn default() -> Self {
        Self {
            src_subpass: 0,
            dst_subpass: 0,
            src_stage_mask: VkPipelineStageFlags::empty(),
            dst_stage_mask: VkPipelineStageFlags::empty(),
            src_access_mask: VkAccessFlags::empty(),
            dst_access_mask: VkAccessFlags::empty(),
            dependency_flags: VkDependencyFlagBits::VK_DEPENDENCY_BY_REGION_BIT,
        }
    }
}

