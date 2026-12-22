use std::ffi::c_void;
use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;

#[repr(C)]
#[derive(Debug)]
pub struct VkPresentInfoKHR {
    pub s_type: VkInfoStructureType,
    pub p_next: *const c_void,
    pub wait_semaphore_count: u32,
    pub p_wait_semaphores: *const VkNonDispatchableHandle,
    pub swapchain_count: u32,
    pub p_swapchains: *const VkNonDispatchableHandle,
    pub p_image_indices: *const u32,
    pub p_results: *mut i32,
}

impl Default for VkPresentInfoKHR {
    fn default() -> Self {
        VkPresentInfoKHR {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_PRESENT_INFO_KHR,
            p_next: std::ptr::null(),
            wait_semaphore_count: 0,
            p_wait_semaphores: std::ptr::null(),
            swapchain_count: 0,
            p_swapchains: std::ptr::null(),
            p_image_indices: std::ptr::null(),
            p_results: std::ptr::null_mut(),
        }
    }
}