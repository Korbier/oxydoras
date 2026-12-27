use std::ffi::c_void;
use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_flags::{VkQueryControlFlags, VkQueryPipelineStatisticFlags};
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_types::VkBool32;
use std::marker::PhantomData;
use crate::binding::vk_chain::{VkExtends, chain_next};

#[repr(C)]
#[derive(Debug)]
pub struct VkCommandBufferInheritanceInfo<'a> {
    pub s_type: VkInfoStructureType,
    p_next: *const c_void,
    pub render_pass: VkNonDispatchableHandle,
    pub subpass: u32,
    pub frame_buffer: VkNonDispatchableHandle,
    pub occlusion_query_enable: VkBool32,
    pub query_flags: VkQueryControlFlags,
    pub pipeline_statistics: VkQueryPipelineStatisticFlags,
    _marker: PhantomData<&'a ()>,
}

impl<'a> VkCommandBufferInheritanceInfo<'a> {
    pub fn render_pass(mut self, render_pass: VkNonDispatchableHandle) -> Self {
        self.render_pass = render_pass;
        self
    }

    pub fn subpass(mut self, subpass: u32) -> Self {
        self.subpass = subpass;
        self
    }

    pub fn frame_buffer(mut self, frame_buffer: VkNonDispatchableHandle) -> Self {
        self.frame_buffer = frame_buffer;
        self
    }

    pub fn occlusion_query_enable(mut self, occlusion_query_enable: VkBool32) -> Self {
        self.occlusion_query_enable = occlusion_query_enable;
        self
    }

    pub fn query_flags(mut self, query_flags: VkQueryControlFlags) -> Self {
        self.query_flags = query_flags;
        self
    }

    pub fn pipeline_statistics(mut self, pipeline_statistics: VkQueryPipelineStatisticFlags) -> Self {
        self.pipeline_statistics = pipeline_statistics;
        self
    }

    /// Ajoute une extension à la chaîne `p_next`.
    pub fn push_next<T: VkExtends<Self>>(mut self, next: &'a mut T) -> Self {
        self.p_next = chain_next::<Self, T>(self.p_next, next);
        self
    }
}

impl Default for VkCommandBufferInheritanceInfo<'_> {
    fn default() -> Self {
        VkCommandBufferInheritanceInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_COMMAND_BUFFER_INHERITANCE_INFO,
            p_next: std::ptr::null(),
            render_pass: VkNonDispatchableHandle::null(),
            subpass: 0,
            frame_buffer: VkNonDispatchableHandle::null(),
            occlusion_query_enable: VkBool32::VK_FALSE,
            query_flags: VkQueryControlFlags::empty(),
            pipeline_statistics: VkQueryPipelineStatisticFlags::empty(),
            _marker: PhantomData,
        }
    }
}
