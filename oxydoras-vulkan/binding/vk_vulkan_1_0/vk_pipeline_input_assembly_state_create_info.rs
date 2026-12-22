use crate::binding::vk_vulkan_1_0::vk_constants::{VkInfoStructureType, VkPrimitiveTopology};
use crate::binding::vk_vulkan_1_0::vk_flags::VkPipelineInputAssemblyStateCreateFlags;
use crate::binding::vk_vulkan_1_0::vk_types::VkBool32;
use std::ffi::c_void;

#[repr(C)]
#[derive(Debug)]
pub struct VkPipelineInputAssemblyStateCreateInfo {
    pub s_type: VkInfoStructureType,
    pub p_next: *const c_void,
    pub flags: VkPipelineInputAssemblyStateCreateFlags,
    pub topology: VkPrimitiveTopology,
    pub primitive_restart_enable: VkBool32,
}

impl Default for VkPipelineInputAssemblyStateCreateInfo {
    fn default() -> Self {
        VkPipelineInputAssemblyStateCreateInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_PIPELINE_INPUT_ASSEMBLY_STATE_CREATE_INFO,
            p_next: std::ptr::null(),
            flags: VkPipelineInputAssemblyStateCreateFlags::empty(),
            topology: VkPrimitiveTopology::VK_PRIMITIVE_TOPOLOGY_TRIANGLE_LIST,
            primitive_restart_enable: VkBool32::VK_FALSE,
        }
    }
}
