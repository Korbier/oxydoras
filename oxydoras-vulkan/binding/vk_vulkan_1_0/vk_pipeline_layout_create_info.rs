use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_flags::VkPipelineLayoutCreateFlags;
use crate::binding::vk_vulkan_1_0::vk_types::VkPushConstantRange;
use std::ffi::c_void;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;

#[repr(C)]
#[derive(Debug)]
pub struct VkPipelineLayoutCreateInfo {
    pub s_type: VkInfoStructureType,
    pub p_next: *const c_void,
    pub flags: VkPipelineLayoutCreateFlags,
    pub set_layout_count: u32,
    pub p_set_layouts: *const VkNonDispatchableHandle,
    pub push_constant_range_count: u32,
    pub p_push_constant_ranges: *const VkPushConstantRange,
}

impl Default for VkPipelineLayoutCreateInfo {
    fn default() -> Self {
        Self {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_PIPELINE_LAYOUT_CREATE_INFO,
            p_next: std::ptr::null(),
            flags: VkPipelineLayoutCreateFlags::default(),
            set_layout_count: 0,
            p_set_layouts: std::ptr::null(),
            push_constant_range_count: 0,
            p_push_constant_ranges: std::ptr::null(),
        }
    }
}
