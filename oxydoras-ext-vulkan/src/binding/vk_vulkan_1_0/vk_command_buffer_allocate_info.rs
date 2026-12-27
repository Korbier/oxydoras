use std::ffi::c_void;
use crate::binding::vk_vulkan_1_0::vk_constants::{VkCommandBufferLevel, VkInfoStructureType};
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;

#[repr(C)]
#[derive(Debug)]
pub struct VkCommandBufferAllocateInfo {
    pub s_type: VkInfoStructureType,
    p_next: *const c_void,
    pub command_pool: *const u64,
    pub level: VkCommandBufferLevel,
    pub command_buffer_count: u32,
}

impl VkCommandBufferAllocateInfo {
    pub fn command_pool(mut self, command_pool: VkNonDispatchableHandle) -> Self {
        self.command_pool = command_pool.0;
        self
    }

    pub fn level(mut self, level: VkCommandBufferLevel) -> Self {
        self.level = level;
        self
    }

    pub fn command_buffer_count(mut self, command_buffer_count: u32) -> Self {
        self.command_buffer_count = command_buffer_count;
        self
    }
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
