use std::ffi::c_void;
use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_types::{VkClearValue, VkRect2D};

#[repr(C)]
#[derive(Debug)]
pub struct VkRenderPassBeginInfo {
    pub s_type: VkInfoStructureType,
    pub p_next: *const c_void,
    pub render_pass: VkNonDispatchableHandle,
    pub framebuffer: VkNonDispatchableHandle,
    pub render_area: VkRect2D,
    pub clear_value_count: u32,
    pub p_clear_values: *const VkClearValue,
}

impl Default for VkRenderPassBeginInfo {
    fn default() -> Self {
        VkRenderPassBeginInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_RENDER_PASS_BEGIN_INFO,
            p_next: std::ptr::null(),
            render_pass: VkNonDispatchableHandle::default(),
            framebuffer: VkNonDispatchableHandle::default(),
            render_area: VkRect2D::default(),
            clear_value_count: u32::default(),
            p_clear_values: std::ptr::null(),
        }
    }
}