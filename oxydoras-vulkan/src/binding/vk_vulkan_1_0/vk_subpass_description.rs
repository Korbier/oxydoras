use crate::binding::vk_vulkan_1_0::vk_attachment_reference::VkAttachmentReference;
use crate::binding::vk_vulkan_1_0::vk_constants::VkPipelineBindPoint;
use crate::binding::vk_vulkan_1_0::vk_flags::VkSubpassDescriptionFlagBits;

#[repr(C)]
#[derive(Debug)]
pub struct VkSubpassDescription {
    pub flags: VkSubpassDescriptionFlagBits,
    pub pipeline_bind_point: VkPipelineBindPoint,
    pub input_attachment_count: u32,
    pub p_input_attachments: *const VkAttachmentReference,
    pub color_attachment_count: u32,
    pub p_color_attachments: *const VkAttachmentReference,
    pub p_resolve_attachments: *const VkAttachmentReference,
    pub p_depth_stencil_attachment: *const VkAttachmentReference,
    pub preserve_attachment_count: u32,
    pub p_preserve_attachments: *const u32,
}

impl Default for VkSubpassDescription {
    fn default() -> Self {
        VkSubpassDescription {
            flags: VkSubpassDescriptionFlagBits::default(),
            pipeline_bind_point: VkPipelineBindPoint::VK_PIPELINE_BIND_POINT_GRAPHICS,
            input_attachment_count: 0,
            p_input_attachments: std::ptr::null(),
            color_attachment_count: 0,
            p_color_attachments: std::ptr::null(),
            p_resolve_attachments: std::ptr::null(),
            p_depth_stencil_attachment: std::ptr::null(),
            preserve_attachment_count: 0,
            p_preserve_attachments: std::ptr::null(),
        }
    }
}
