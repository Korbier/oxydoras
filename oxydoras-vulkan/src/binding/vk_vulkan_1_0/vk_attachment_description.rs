use crate::binding::vk_vulkan_1_0::vk_constants::{
    VkAttachmentLoadOp, VkAttachmentStoreOp, VkFormat, VkImageLayout,
};
use crate::binding::vk_vulkan_1_0::vk_flags::{VkAttachmentDescriptionFlags, VkSampleCountFlags};

#[repr(C)]
#[derive(Debug)]
pub struct VkAttachmentDescription {
    pub flags: VkAttachmentDescriptionFlags,
    pub format: VkFormat,
    pub samples: VkSampleCountFlags,
    pub load_op: VkAttachmentLoadOp,
    pub store_op: VkAttachmentStoreOp,
    pub stencil_load_op: VkAttachmentLoadOp,
    pub stencil_store_op: VkAttachmentStoreOp,
    pub initial_layout: VkImageLayout,
    pub final_layout: VkImageLayout,
}

impl Default for VkAttachmentDescription {
    fn default() -> Self {
        VkAttachmentDescription {
            flags: VkAttachmentDescriptionFlags::default(),
            format: VkFormat::VK_FORMAT_UNDEFINED,
            samples: VkSampleCountFlags::VK_SAMPLE_COUNT_1_BIT,
            load_op: VkAttachmentLoadOp::VK_ATTACHMENT_LOAD_OP_DONT_CARE,
            store_op: VkAttachmentStoreOp::VK_ATTACHMENT_STORE_OP_DONT_CARE,
            stencil_load_op: VkAttachmentLoadOp::VK_ATTACHMENT_LOAD_OP_DONT_CARE,
            stencil_store_op: VkAttachmentStoreOp::VK_ATTACHMENT_STORE_OP_DONT_CARE,
            initial_layout: VkImageLayout::VK_IMAGE_LAYOUT_UNDEFINED,
            final_layout: VkImageLayout::VK_IMAGE_LAYOUT_UNDEFINED,
        }
    }
}
