use std::ffi::c_void;
use crate::binding::vk_vulkan_1_0::vk_constants::{VkFormat, VkInfoStructureType};
use std::marker::PhantomData;
use crate::binding::vk_chain::{impl_extends, impl_tagged_structure};
use crate::binding::vk_vulkan_1_0::vk_graphics_pipeline_create_info::VkGraphicsPipelineCreateInfo;

#[repr(C)]
#[derive(Debug)]
pub struct VkPipelineRenderingCreateInfo<'a> {
    pub s_type: VkInfoStructureType,
    p_next: *const c_void,
    pub view_mask: u32,
    color_attachment_count: u32,
    p_color_attachment_formats: *const VkFormat,
    pub depth_attachment_format: VkFormat,
    pub stencil_attachment_format: VkFormat,
    _marker: PhantomData<&'a ()>,
}

impl<'a> VkPipelineRenderingCreateInfo<'a> {
    pub fn view_mask(mut self, view_mask: u32) -> Self {
        self.view_mask = view_mask;
        self
    }

    pub fn color_attachment_formats(mut self, color_attachment_formats: &'a [VkFormat]) -> Self {
        self.color_attachment_count = color_attachment_formats.len() as _;
        self.p_color_attachment_formats = color_attachment_formats.as_ptr();
        self
    }

    pub fn depth_attachment_format(mut self, depth_attachment_format: VkFormat) -> Self {
        self.depth_attachment_format = depth_attachment_format;
        self
    }

    pub fn stencil_attachment_format(mut self, stencil_attachment_format: VkFormat) -> Self {
        self.stencil_attachment_format = stencil_attachment_format;
        self
    }
}

impl Default for VkPipelineRenderingCreateInfo<'_> {
    fn default() -> Self {
        VkPipelineRenderingCreateInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_PIPELINE_RENDERING_CREATE_INFO,
            p_next: std::ptr::null(),
            view_mask: 0,
            color_attachment_count: 0,
            p_color_attachment_formats: std::ptr::null(),
            depth_attachment_format: VkFormat::VK_FORMAT_UNDEFINED,
            stencil_attachment_format: VkFormat::VK_FORMAT_UNDEFINED,
            _marker: PhantomData,
        }
    }
}

impl_tagged_structure!(VkPipelineRenderingCreateInfo);
impl_extends!(VkPipelineRenderingCreateInfo => VkGraphicsPipelineCreateInfo);
