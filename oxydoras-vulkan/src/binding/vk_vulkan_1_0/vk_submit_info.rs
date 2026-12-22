use std::ffi::c_void;
use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_flags::VkPipelineStageFlags;
use crate::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;

#[repr(C)]
#[derive(Debug)]
pub struct VkSubmitInfo {
    pub s_type: VkInfoStructureType,
    pub p_next: *const c_void,
    pub wait_semaphore_count: u32,
    pub p_wait_semaphores: *const VkNonDispatchableHandle,
    pub p_wait_dst_stage_mask: *const VkPipelineStageFlags,
    pub command_buffer_count: u32,
    pub p_command_buffers: *const VkHandle,
    pub signal_semaphore_count: u32,
    pub p_signal_semaphores: *const VkNonDispatchableHandle,
}

impl Default for VkSubmitInfo {
    fn default() -> Self {
        VkSubmitInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_SUBMIT_INFO,
            p_next: std::ptr::null(),
            wait_semaphore_count: 0,
            p_wait_semaphores: std::ptr::null(),
            p_wait_dst_stage_mask: std::ptr::null(),
            command_buffer_count: 0,
            p_command_buffers: std::ptr::null(),
            signal_semaphore_count: 0,
            p_signal_semaphores: std::ptr::null(),
        }
    }
}