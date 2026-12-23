use std::ffi::c_void;
use crate::binding::vk_vulkan::VkVulkan;
use crate::binding::vk_vulkan_1_0::vk_constants::{VkCompareOp, VkDynamicState, VkFormat};
use crate::binding::vk_vulkan_1_0::vk_flags::VkCullModeFlags;
use crate::binding::vk_vulkan_1_0::vk_graphics_pipeline_create_info::VkGraphicsPipelineCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_pipeline_color_blend_attachment_state::VkPipelineColorBlendAttachmentState;
use crate::binding::vk_vulkan_1_0::vk_pipeline_color_blend_state_create_info::VkPipelineColorBlendStateCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_pipeline_depth_stencil_state_create_info::VkPipelineDepthStencilStateCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_pipeline_dynamic_state_create_info::VkPipelineDynamicStateCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_pipeline_input_assembly_state_create_info::VkPipelineInputAssemblyStateCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_pipeline_multisample_create_info::VkPipelineMultisampleCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_pipeline_rasterization_state_create_info::VkPipelineRasterizationStateCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_pipeline_shader_stage_create_info::VkPipelineShaderStageCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_pipeline_vertex_input_state_create_info::{VkPipelineVertexInputStateCreateInfo, VkVertexInputAttributeDescription, VkVertexInputBindingDescription};
use crate::binding::vk_vulkan_1_0::vk_pipeline_viewport_state_create_info::VkPipelineViewportStateCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_types::{VkBool32, VkExtent2D};
use crate::binding::vk_vulkan_1_3::vk_pipeline_rendering_create_info::VkPipelineRenderingCreateInfo;
use crate::errors::vk_error::VkError;
use crate::wrappers::device::Device;
use crate::wrappers::pipeline_layout::PipelineLayout;
use crate::wrappers::shader_module::VkShaderModule;

#[derive(Debug)]
pub struct PipelineDescription<'a> {

    pub extent: VkExtent2D,

    pub shader_modules: &'a [VkShaderModule],

    pub vertex_input_binding_description: &'a [VkVertexInputBindingDescription],
    pub vertex_input_attribute_description: &'a [VkVertexInputAttributeDescription],

    pub color_blend_attachment_states: &'a [VkPipelineColorBlendAttachmentState],
    pub dynamic_states: &'a [VkDynamicState],

    pub rendering_color_attachment_formats: &'a [VkFormat],
    pub rendering_depth_attachment_format: VkFormat,
    pub rendering_stencil_attachment_format: VkFormat,

    pub depth_test_enable: bool,
    pub depth_write_enable: bool,
    pub depth_compare_op: VkCompareOp,

    pub rasterization_culling: VkCullModeFlags

}

impl Default for PipelineDescription<'_> {
    fn default() -> Self {

        let default_depth_info = VkPipelineDepthStencilStateCreateInfo::default();

        PipelineDescription {
            extent: VkExtent2D::default(),
            shader_modules: &[],
            vertex_input_binding_description: &[],
            vertex_input_attribute_description: &[],
            color_blend_attachment_states: &[],
            dynamic_states: &[],
            rendering_color_attachment_formats: &[],
            rendering_depth_attachment_format: VkFormat::VK_FORMAT_UNDEFINED,
            rendering_stencil_attachment_format: VkFormat::VK_FORMAT_UNDEFINED,
            depth_test_enable: default_depth_info.depth_test_enable.as_bool(),
            depth_write_enable: default_depth_info.depth_write_enable.as_bool(),
            depth_compare_op: default_depth_info.depth_compare_op,
            rasterization_culling: VkCullModeFlags::VK_CULL_MODE_BACK_BIT
        }
    }
}

#[derive(Debug, Default)]
pub struct Pipeline {
    pub(crate) vk_handle: VkNonDispatchableHandle,
}

/// Wrapper pattern
///
/// new(...)
///     Creates the Vulkan object.
///
/// handle()
///     Returns the underlying Vulkan handle.
///
/// destroy(...)
///     Releases the Vulkan resource.
impl Pipeline {

    pub fn new(vk_vulkan: &VkVulkan, vk_device: &Device, pipeline_layout: &PipelineLayout, description: &PipelineDescription) -> Result<Self, VkError> {

        let mut pipeline = Pipeline::default();

        let shader_stage_create_info = Pipeline::create_shader_stages_create_info(&description);

        let mut create_info = VkGraphicsPipelineCreateInfo::default();
        create_info.layout = pipeline_layout.handle();
        create_info.stage_count = description.shader_modules.len() as _;
        create_info.p_stages = shader_stage_create_info.as_ptr();
        create_info.p_vertex_input_state = &Pipeline::create_pipeline_vertex_input_state_create_info(&description);
        create_info.p_input_assembly_state = &VkPipelineInputAssemblyStateCreateInfo::default();
        create_info.p_viewport_state = &Pipeline::create_pipeline_viewport_state_create_info(&description);
        create_info.p_rasterization_state = &Pipeline::create_pipeline_rasterization_state_create_info(&description);
        create_info.p_multisample_state = &VkPipelineMultisampleCreateInfo::default();
        create_info.p_depth_stencil_state = &Pipeline::create_pipeline_depth_stencil_state_create_info(&description);
        create_info.p_color_blend_state = &Pipeline::create_pipeline_color_blend_state_create_info(&description);
        create_info.p_dynamic_state = &Pipeline::create_pipeline_dynamic_state_create_info(&description);

        //Enable dynamic rendering
        create_info.p_next = &Pipeline::create_pipeline_rendering_create_info(&description) as *const _ as *const c_void;
        create_info.render_pass = VkNonDispatchableHandle::null();
        create_info.subpass = 0;

        let mut pipelines = [VkNonDispatchableHandle::default()];

        vk_vulkan.vk_vulkan_1_0.vk_create_graphics_pipelines(
            &vk_device.vk_handle,
            &[create_info],
            &mut pipelines,
        );

        pipeline.vk_handle = pipelines[0];

        Ok(pipeline)

    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle
    }

    pub fn destroy(&self, vk_vulkan: &VkVulkan, device: &Device) {
        vk_vulkan
            .vk_vulkan_1_0
            .vk_destroy_pipeline(&device.vk_handle, self.vk_handle);
    }

}

impl Pipeline {

    fn create_shader_stages_create_info(description: &PipelineDescription) -> Vec<VkPipelineShaderStageCreateInfo> {
        description.shader_modules.iter().map(|shader_module| {
            VkPipelineShaderStageCreateInfo {
                stage: shader_module.stage,
                module: shader_module.handle(),
                p_name: c"main".as_ptr() as _,
                ..Default::default()
            }
        }).collect()
    }

    fn create_pipeline_vertex_input_state_create_info(description: &PipelineDescription) -> VkPipelineVertexInputStateCreateInfo {
        VkPipelineVertexInputStateCreateInfo {
            vertex_binding_description_count: description.vertex_input_binding_description.len() as _,
            p_vertex_binding_descriptions: description.vertex_input_binding_description.as_ptr(),
            vertex_attribute_description_count: description.vertex_input_attribute_description.len() as _,
            p_vertex_attribute_descriptions: description.vertex_input_attribute_description.as_ptr(),
            ..Default::default()
        }
    }

    fn create_pipeline_viewport_state_create_info(description: &PipelineDescription) -> VkPipelineViewportStateCreateInfo {
        VkPipelineViewportStateCreateInfo::new(description.extent.width(), description.extent.height())
    }

    fn create_pipeline_rasterization_state_create_info(description: &PipelineDescription) -> VkPipelineRasterizationStateCreateInfo {
        VkPipelineRasterizationStateCreateInfo {
            cull_mode: description.rasterization_culling,
            ..Default::default()
        }
    }

    fn create_pipeline_depth_stencil_state_create_info(description: &PipelineDescription) -> VkPipelineDepthStencilStateCreateInfo {
        VkPipelineDepthStencilStateCreateInfo {
            depth_test_enable: VkBool32::from_bool(description.depth_test_enable),
            depth_write_enable: VkBool32::from_bool(description.depth_write_enable),
            depth_compare_op: description.depth_compare_op,
            ..Default::default()
        }
    }

    fn create_pipeline_color_blend_state_create_info(description: &PipelineDescription) -> VkPipelineColorBlendStateCreateInfo {
        VkPipelineColorBlendStateCreateInfo {
            attachment_count: description.color_blend_attachment_states.len() as _,
            p_attachments: description.color_blend_attachment_states.as_ptr(),
            ..Default::default()
        }
    }

    fn create_pipeline_dynamic_state_create_info(description: &PipelineDescription) -> VkPipelineDynamicStateCreateInfo {
        VkPipelineDynamicStateCreateInfo {
            dynamic_state_count: description.dynamic_states.len() as _,
            p_dynamic_states: description.dynamic_states.as_ptr(),
            ..Default::default()
        }
    }

    fn create_pipeline_rendering_create_info(description: &PipelineDescription) -> VkPipelineRenderingCreateInfo {
        VkPipelineRenderingCreateInfo {
            color_attachment_count: description.rendering_color_attachment_formats.len() as _,
            p_color_attachment_formats: description.rendering_color_attachment_formats.as_ptr(),
            depth_attachment_format: description.rendering_depth_attachment_format,
            stencil_attachment_format: description.rendering_stencil_attachment_format,
            ..Default::default()
        }
    }

}