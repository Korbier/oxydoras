use crate::binding::vk_vulkan_1_0::vk_attachment_description::VkAttachmentDescription;
use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_flags::VkRenderPassCreateFlags;
use crate::binding::vk_vulkan_1_0::vk_subpass_dependency::VkSubpassDependency;
use crate::binding::vk_vulkan_1_0::vk_subpass_description::VkSubpassDescription;
use std::ffi::c_void;

#[repr(C)]
#[derive(Debug)]
pub struct VkRenderPassCreateInfo {
    pub s_type: VkInfoStructureType,
    pub p_next: *const c_void,
    pub flags: VkRenderPassCreateFlags,
    pub attachment_count: u32,
    pub p_attachments: *const VkAttachmentDescription,
    pub subpass_count: u32,
    pub p_subpasses: *const VkSubpassDescription,
    pub dependency_count: u32,
    pub p_dependencies: *const VkSubpassDependency,
}

impl Default for VkRenderPassCreateInfo {
    fn default() -> Self {
        VkRenderPassCreateInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_RENDER_PASS_CREATE_INFO,
            p_next: std::ptr::null(),
            flags: VkRenderPassCreateFlags::default(),
            attachment_count: 0,
            p_attachments: std::ptr::null(),
            subpass_count: 0,
            p_subpasses: std::ptr::null(),
            dependency_count: 0,
            p_dependencies: std::ptr::null(),
        }
    }
}
