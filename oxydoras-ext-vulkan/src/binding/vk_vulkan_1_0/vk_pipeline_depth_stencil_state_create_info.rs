use crate::binding::vk_vulkan_1_0::vk_constants::{VkCompareOp, VkInfoStructureType};
use crate::binding::vk_vulkan_1_0::vk_flags::{VkPipelineDepthStencilStateCreateFlags};
use crate::binding::vk_vulkan_1_0::vk_types::VkBool32;
use std::ffi::c_void;
use crate::binding::vk_vulkan_1_0::vk_stencil_op_state::VkStencilOpState;

#[repr(C)]
#[derive(Debug)]
pub struct VkPipelineDepthStencilStateCreateInfo {
    pub s_type: VkInfoStructureType,
    p_next: *const c_void,
    pub flags: VkPipelineDepthStencilStateCreateFlags,
    pub depth_test_enable: VkBool32,
    pub depth_write_enable: VkBool32,
    pub depth_compare_op: VkCompareOp,
    pub depth_bounds_test_enable: VkBool32,
    pub stencil_test_enable: VkBool32,
    pub front: VkStencilOpState,
    pub back: VkStencilOpState,
    pub min_depth_bounds: f32,
    pub max_depth_bounds: f32,
}

impl VkPipelineDepthStencilStateCreateInfo {
    pub fn flags(mut self, flags: VkPipelineDepthStencilStateCreateFlags) -> Self {
        self.flags = flags;
        self
    }

    pub fn depth_test_enable(mut self, depth_test_enable: VkBool32) -> Self {
        self.depth_test_enable = depth_test_enable;
        self
    }

    pub fn depth_write_enable(mut self, depth_write_enable: VkBool32) -> Self {
        self.depth_write_enable = depth_write_enable;
        self
    }

    pub fn depth_compare_op(mut self, depth_compare_op: VkCompareOp) -> Self {
        self.depth_compare_op = depth_compare_op;
        self
    }

    pub fn depth_bounds_test_enable(mut self, depth_bounds_test_enable: VkBool32) -> Self {
        self.depth_bounds_test_enable = depth_bounds_test_enable;
        self
    }

    pub fn stencil_test_enable(mut self, stencil_test_enable: VkBool32) -> Self {
        self.stencil_test_enable = stencil_test_enable;
        self
    }

    pub fn front(mut self, front: VkStencilOpState) -> Self {
        self.front = front;
        self
    }

    pub fn back(mut self, back: VkStencilOpState) -> Self {
        self.back = back;
        self
    }

    pub fn min_depth_bounds(mut self, min_depth_bounds: f32) -> Self {
        self.min_depth_bounds = min_depth_bounds;
        self
    }

    pub fn max_depth_bounds(mut self, max_depth_bounds: f32) -> Self {
        self.max_depth_bounds = max_depth_bounds;
        self
    }
}

impl Default for VkPipelineDepthStencilStateCreateInfo {
    fn default() -> Self {
        VkPipelineDepthStencilStateCreateInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_PIPELINE_DEPTH_STENCIL_STATE_CREATE_INFO,
            p_next: std::ptr::null(),
            flags: VkPipelineDepthStencilStateCreateFlags::empty(),
            depth_test_enable: VkBool32::VK_FALSE,
            depth_write_enable: VkBool32::VK_FALSE,
            depth_compare_op: VkCompareOp::VK_COMPARE_OP_LESS_OR_EQUAL,
            depth_bounds_test_enable: VkBool32::VK_FALSE,
            stencil_test_enable: VkBool32::VK_FALSE,
            front: VkStencilOpState::default(),
            back: VkStencilOpState::default(),
            min_depth_bounds: 0.0,
            max_depth_bounds: 1.0,
        }
    }
}
