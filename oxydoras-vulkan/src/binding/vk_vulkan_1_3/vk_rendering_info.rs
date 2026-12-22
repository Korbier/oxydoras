use std::ffi::c_void;
use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_types::VkRect2D;
use crate::binding::vk_vulkan_1_3::vk_flags::VkRenderingFlags;
use crate::binding::vk_vulkan_1_3::vk_rendering_attachment_info::VkRenderingAttachmentInfo;

#[repr(C)]
#[derive(Debug)]
pub struct VkRenderingInfo {
    pub s_type: VkInfoStructureType,
    pub p_next: *const c_void,
    pub flags: VkRenderingFlags,
    pub render_area: VkRect2D,
    pub layer_count: u32,
    pub view_mask: u32,
    pub color_attachment_count: u32,
    pub p_color_attachments: *const VkRenderingAttachmentInfo,
    pub p_depth_attachment: *const VkRenderingAttachmentInfo,
    pub p_stencil_attachment: *const VkRenderingAttachmentInfo,
}

impl Default for VkRenderingInfo {
    fn default() -> Self {
        VkRenderingInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_RENDERING_INFO,
            p_next: std::ptr::null(),
            flags: VkRenderingFlags::empty(),
            render_area: VkRect2D::default(),
            layer_count: 1,
            view_mask: 0,
            color_attachment_count: 0,
            p_color_attachments: std::ptr::null(),
            p_depth_attachment: std::ptr::null(),
            p_stencil_attachment: std::ptr::null(),
        }
    }
}