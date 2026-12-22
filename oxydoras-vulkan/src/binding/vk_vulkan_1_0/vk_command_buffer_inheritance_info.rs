use std::ffi::c_void;
use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_flags::{VkQueryControlFlags, VkQueryPipelineStatisticFlags};
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_types::VkBool32;

#[repr(C)]
#[derive(Debug)]
pub struct VkCommandPoolCreateInfo {
    pub s_type: VkInfoStructureType,
    pub p_next: *const c_void,
    pub render_pass: *const VkNonDispatchableHandle,
    pub subpass: u32,
    pub frame_buffer: *const VkNonDispatchableHandle,
    pub occlusion_query_enable: VkBool32,
    pub query_flags: VkQueryControlFlags,
    pub pipeline_statistics: VkQueryPipelineStatisticFlags,
}
