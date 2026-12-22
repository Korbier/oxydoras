use crate::binding::vk_vulkan_1_0::vk_constants::{
    VkFormat, VkInfoStructureType, VkVertexInputRate,
};
use crate::binding::vk_vulkan_1_0::vk_flags::VkPipelineVertexInputStateCreateFlags;
use std::ffi::c_void;

#[repr(C)]
#[derive(Debug)]
pub struct VkPipelineVertexInputStateCreateInfo {
    pub s_type: VkInfoStructureType,
    pub p_next: *const c_void,
    pub flags: VkPipelineVertexInputStateCreateFlags,
    pub vertex_binding_description_count: u32,
    pub p_vertex_binding_descriptions: *const VkVertexInputBindingDescription,
    pub vertex_attribute_description_count: u32,
    pub p_vertex_attribute_descriptions: *const VkVertexInputAttributeDescription,
}

impl Default for VkPipelineVertexInputStateCreateInfo {
    fn default() -> Self {
        VkPipelineVertexInputStateCreateInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_PIPELINE_VERTEX_INPUT_STATE_CREATE_INFO,
            p_next: std::ptr::null(),
            flags: VkPipelineVertexInputStateCreateFlags::default(),
            vertex_binding_description_count: 0,
            p_vertex_binding_descriptions: std::ptr::null(),
            vertex_attribute_description_count: 0,
            p_vertex_attribute_descriptions: std::ptr::null(),
        }
    }
}

#[repr(C)]
#[derive(Debug)]
pub struct VkVertexInputBindingDescription {
    pub binding: u32,
    pub stride: u32,
    pub input_rate: VkVertexInputRate,
}

#[repr(C)]
#[derive(Debug)]
pub struct VkVertexInputAttributeDescription {
    pub location: u32,
    pub binding: u32,
    pub format: VkFormat,
    pub offset: u32,
}

impl VkVertexInputAttributeDescription {
    pub fn new(binding: u32, location: u32, format: VkFormat, offset: u32) -> Self {
        VkVertexInputAttributeDescription {
            location,
            binding,
            format,
            offset
        }
    }
}
