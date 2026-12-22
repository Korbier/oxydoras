use std::ffi::{c_void};
use std::ptr;
use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_flags::{VkCommandPoolCreateFlags};

#[repr(C)]
#[derive(Debug)]
pub struct VkCommandPoolCreateInfo {
    pub s_type: VkInfoStructureType,
    pub p_next: *const c_void,
    pub flags: VkCommandPoolCreateFlags,
    pub queue_family_index: u32,
}

impl Default for VkCommandPoolCreateInfo {
    fn default() -> Self {
        VkCommandPoolCreateInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO,
            p_next: ptr::null(),
            flags: VkCommandPoolCreateFlags::default(),
            queue_family_index: u32::default(),
        }
    }
}
