use crate::binding::vk_vulkan_1_0::vk_constants::{VkDynamicState, VkInfoStructureType};
use crate::binding::vk_vulkan_1_0::vk_flags::VkPipelineDynamicStateCreateFlags;
use std::ffi::c_void;

#[repr(C)]
#[derive(Debug)]
pub struct VkPipelineDynamicStateCreateInfo {
    pub s_type: VkInfoStructureType,
    pub p_next: *const c_void,
    pub flags: VkPipelineDynamicStateCreateFlags,
    pub dynamic_state_count: u32,
    pub p_dynamic_states: *const VkDynamicState,
}

impl Default for VkPipelineDynamicStateCreateInfo {
    fn default() -> Self {
        VkPipelineDynamicStateCreateInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_PIPELINE_DYNAMIC_STATE_CREATE_INFO,
            p_next: std::ptr::null(),
            flags: VkPipelineDynamicStateCreateFlags::empty(),
            dynamic_state_count: 0,
            p_dynamic_states: std::ptr::null(),
        }
    }
}
