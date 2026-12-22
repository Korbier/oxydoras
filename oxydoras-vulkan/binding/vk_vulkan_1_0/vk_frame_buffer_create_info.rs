use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_flags::{VkFramebufferCreateFlags};
use std::ffi::c_void;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;

#[repr(C)]
#[derive(Debug)]
pub struct VkFramebufferCreateInfo  {
    pub s_type: VkInfoStructureType,
    pub p_next: *const c_void,
    pub flags: VkFramebufferCreateFlags,
    pub render_pass: VkNonDispatchableHandle,
    pub attachment_count: u32,
    pub p_attachments: *const VkNonDispatchableHandle,
    pub width: u32,
    pub height: u32,
    pub layers: u32
}

impl Default for VkFramebufferCreateInfo {
    fn default() -> Self {
        Self {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_FRAMEBUFFER_CREATE_INFO,
            p_next: std::ptr::null(),
            flags: VkFramebufferCreateFlags::default(),
            render_pass: VkNonDispatchableHandle::default(),
            attachment_count: u32::default(),
            p_attachments: std::ptr::null(),
            width: u32::default(),
            height: u32::default(),
            layers: u32::default(),
        }
    }
}
