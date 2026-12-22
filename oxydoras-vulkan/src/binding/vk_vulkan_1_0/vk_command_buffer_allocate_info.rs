use std::ffi::c_void;
use crate::binding::vk_vulkan_1_0::vk_constants::{VkCommandBufferLevel, VkInfoStructureType};

#[repr(C)]
#[derive(Debug)]
pub struct VkCommandBufferAllocateInfo {
    pub s_type: VkInfoStructureType,
    pub p_next: *const c_void,
    pub command_pool: *const u64,
    pub level: VkCommandBufferLevel,
    pub command_buffer_count: u32,
}

impl Default for VkCommandBufferAllocateInfo {
    fn default() -> Self {
        VkCommandBufferAllocateInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO,
            p_next: std::ptr::null(),
            command_pool: std::ptr::null(),
            level: VkCommandBufferLevel::VK_COMMAND_BUFFER_LEVEL_PRIMARY,
            command_buffer_count: u32::default(),
        }
    }
}
