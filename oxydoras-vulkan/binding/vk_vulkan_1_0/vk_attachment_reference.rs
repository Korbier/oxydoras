use crate::binding::vk_vulkan_1_0::vk_constants::VkImageLayout;

#[repr(C)]
#[derive(Debug)]
pub struct VkAttachmentReference {
    pub attachment: u32,
    pub layout: VkImageLayout,
}
