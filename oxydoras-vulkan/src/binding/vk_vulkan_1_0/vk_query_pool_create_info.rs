use crate::binding::vk_vulkan_1_0::vk_constants::{VkInfoStructureType, VkQueryType};
use crate::binding::vk_vulkan_1_0::vk_flags::{VkQueryPipelineStatisticFlags, VkQueryPoolCreateFlags};
use std::ffi::c_void;
use std::ptr;

#[repr(C)]
#[derive(Debug)]
pub struct VkQueryPoolCreateInfo {
    pub s_type: VkInfoStructureType,
    p_next: *const c_void,
    pub flags: VkQueryPoolCreateFlags,
    pub query_type: VkQueryType,
    pub query_count: u32,
    pub pipeline_statistics: VkQueryPipelineStatisticFlags,
}

impl VkQueryPoolCreateInfo {
    pub fn flags(mut self, flags: VkQueryPoolCreateFlags) -> Self {
        self.flags = flags;
        self
    }

    pub fn query_type(mut self, query_type: VkQueryType) -> Self {
        self.query_type = query_type;
        self
    }

    pub fn query_count(mut self, query_count: u32) -> Self {
        self.query_count = query_count;
        self
    }

    pub fn pipeline_statistics(mut self, pipeline_statistics: VkQueryPipelineStatisticFlags) -> Self {
        self.pipeline_statistics = pipeline_statistics;
        self
    }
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
