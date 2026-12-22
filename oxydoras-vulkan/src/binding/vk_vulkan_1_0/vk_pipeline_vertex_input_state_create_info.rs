use crate::binding::vk_vulkan_1_0::vk_constants::{
    VkFormat, VkInfoStructureType, VkVertexInputRate,
};
use crate::binding::vk_vulkan_1_0::vk_flags::VkPipelineVertexInputStateCreateFlags;
use std::ffi::c_void;
use std::marker::PhantomData;
use crate::binding::vk_chain::{VkExtends, chain_next};

#[repr(C)]
#[derive(Debug)]
pub struct VkPipelineVertexInputStateCreateInfo<'a> {
    pub s_type: VkInfoStructureType,
    p_next: *const c_void,
    pub flags: VkPipelineVertexInputStateCreateFlags,
    vertex_binding_description_count: u32,
    p_vertex_binding_descriptions: *const VkVertexInputBindingDescription,
    vertex_attribute_description_count: u32,
    p_vertex_attribute_descriptions: *const VkVertexInputAttributeDescription,
    _marker: PhantomData<&'a ()>,
}

impl<'a> VkPipelineVertexInputStateCreateInfo<'a> {
    pub fn flags(mut self, flags: VkPipelineVertexInputStateCreateFlags) -> Self {
        self.flags = flags;
        self
    }

    pub fn vertex_binding_descriptions(mut self, vertex_binding_descriptions: &'a [VkVertexInputBindingDescription]) -> Self {
        self.vertex_binding_description_count = vertex_binding_descriptions.len() as _;
        self.p_vertex_binding_descriptions = vertex_binding_descriptions.as_ptr();
        self
    }

    pub fn vertex_attribute_descriptions(mut self, vertex_attribute_descriptions: &'a [VkVertexInputAttributeDescription]) -> Self {
        self.vertex_attribute_description_count = vertex_attribute_descriptions.len() as _;
        self.p_vertex_attribute_descriptions = vertex_attribute_descriptions.as_ptr();
        self
    }

    /// Ajoute une extension à la chaîne `p_next`.
    pub fn push_next<T: VkExtends<Self>>(mut self, next: &'a mut T) -> Self {
        self.p_next = chain_next::<Self, T>(self.p_next, next);
        self
    }
}

impl Default for VkPipelineVertexInputStateCreateInfo<'_> {
    fn default() -> Self {
        VkPipelineVertexInputStateCreateInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_PIPELINE_VERTEX_INPUT_STATE_CREATE_INFO,
            p_next: std::ptr::null(),
            flags: VkPipelineVertexInputStateCreateFlags::default(),
            vertex_binding_description_count: 0,
            p_vertex_binding_descriptions: std::ptr::null(),
            vertex_attribute_description_count: 0,
            p_vertex_attribute_descriptions: std::ptr::null(),
            _marker: PhantomData,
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
