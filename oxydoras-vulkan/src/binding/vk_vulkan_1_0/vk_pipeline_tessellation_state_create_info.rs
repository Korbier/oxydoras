use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_flags::{VkPipelineTessellationStateCreateFlags};
use std::ffi::c_void;

#[repr(C)]
#[derive(Debug)]
pub struct VkPipelineTessellationStateCreateInfo {
    pub s_type: VkInfoStructureType,
    p_next: *const c_void,
    pub flags: VkPipelineTessellationStateCreateFlags,
    pub patch_control_points: u32,
}

impl VkPipelineTessellationStateCreateInfo {
    pub fn flags(mut self, flags: VkPipelineTessellationStateCreateFlags) -> Self {
        self.flags = flags;
        self
    }

    pub fn patch_control_points(mut self, patch_control_points: u32) -> Self {
        self.patch_control_points = patch_control_points;
        self
    }
}

impl Default for VkPipelineTessellationStateCreateInfo {
    fn default() -> Self {
        VkPipelineTessellationStateCreateInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_PIPELINE_TESSELLATION_STATE_CREATE_INFO,
            p_next: std::ptr::null(),
            flags: VkPipelineTessellationStateCreateFlags::default(),
            patch_control_points: 0,
        }
    }
}
