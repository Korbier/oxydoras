use crate::binding::vk_vulkan_1_0::vk_constants::{VkInfoStructureType, VkQueryType};
use crate::binding::vk_vulkan_1_0::vk_flags::{VkQueryPipelineStatisticFlags, VkQueryPoolCreateFlags};
use std::ffi::c_void;
use std::ptr;

#[repr(C)]
#[derive(Debug)]
pub struct VkQueryPoolCreateInfo {
    pub s_type: VkInfoStructureType,
    pub p_next: *const c_void,
    pub flags: VkQueryPoolCreateFlags,
    pub query_type: VkQueryType,
    pub query_count: u32,
    pub pipeline_statistics: VkQueryPipelineStatisticFlags,
}

impl Default for VkQueryPoolCreateInfo {
    fn default() -> Self {
        VkQueryPoolCreateInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_QUERY_POOL_CREATE_INFO,
            p_next: ptr::null(),
            flags: VkQueryPoolCreateFlags::default(),
            query_type: VkQueryType::VK_QUERY_TYPE_TIMESTAMP,
            query_count: 0,
            pipeline_statistics: VkQueryPipelineStatisticFlags::default(),
        }
    }
}
