use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_flags::{VkFenceCreateFlags};
use std::ffi::{c_void};
use std::ptr;

#[repr(C)]
#[derive(Debug)]
pub struct VkFenceCreateInfo {
    pub s_type: VkInfoStructureType,
    p_next: *const c_void,
    pub flags: VkFenceCreateFlags,
}

impl VkFenceCreateInfo {
    pub fn flags(mut self, flags: VkFenceCreateFlags) -> Self {
        self.flags = flags;
        self
    }
}

impl Default for VkFenceCreateInfo {
    fn default() -> Self {
        VkFenceCreateInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_FENCE_CREATE_INFO,
            p_next: ptr::null(),
            flags: VkFenceCreateFlags::default(),
        }
    }
}
