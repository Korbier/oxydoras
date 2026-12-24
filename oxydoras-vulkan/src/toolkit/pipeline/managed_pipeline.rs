use std::sync::Arc;
use crate::binding::vk_vulkan_1_0::vk_constants::{VkCompareOp, VkDynamicState, VkFormat};
use crate::binding::vk_vulkan_1_0::vk_flags::{VkCullModeFlags, VkShaderStageFlags};
use crate::binding::vk_vulkan_1_0::vk_pipeline_color_blend_attachment_state::VkPipelineColorBlendAttachmentState;
use crate::binding::vk_vulkan_1_0::vk_pipeline_vertex_input_state_create_info::{VkVertexInputAttributeDescription, VkVertexInputBindingDescription};
use crate::binding::vk_vulkan_1_0::vk_types::VkExtent2D;
use crate::engine::pipeline::managed_pipeline_layout::ManagedPipelineLayout;
use crate::engine::vulkan_context::VulkanContext;
use crate::errors::vk_error::VkError;
use crate::wrappers::pipeline::{Pipeline, PipelineDescription};
use crate::wrappers::shader_module::{ShaderModuleDescription, VkShaderModule};

pub struct ManagedPipelineDescription<'a> {

    pub extent: VkExtent2D,
    pub shaders: Vec<(&'a str, VkShaderStageFlags)>,

    pub vertex_input_binding_description: &'a [VkVertexInputBindingDescription],
    pub vertex_input_attribute_description: &'a [VkVertexInputAttributeDescription],

    pub color_blend_attachment_states: &'a [VkPipelineColorBlendAttachmentState],
    pub dynamic_states: &'a [VkDynamicState],

    pub rendering_color_attachment_formats: &'a [VkFormat],
    pub rendering_depth_attachment_format: VkFormat,
    pub rendering_stencil_attachment_format: VkFormat,

    pub depth_write_enable: bool,
    pub cull_mode: VkCullModeFlags

}

impl Default for ManagedPipelineDescription<'_> {
    fn default() -> Self {
        ManagedPipelineDescription {
            extent: VkExtent2D::default(),
            shaders: vec![],
            vertex_input_binding_description: &[],
            vertex_input_attribute_description: &[],
            dynamic_states: &[
                VkDynamicState::VK_DYNAMIC_STATE_VIEWPORT,
                VkDynamicState::VK_DYNAMIC_STATE_SCISSOR
            ],
            color_blend_attachment_states: &[],
            rendering_color_attachment_formats: &[],
            rendering_depth_attachment_format: VkFormat::VK_FORMAT_UNDEFINED,
            rendering_stencil_attachment_format: VkFormat::VK_FORMAT_UNDEFINED,
            depth_write_enable: true,
            cull_mode: VkCullModeFlags::VK_CULL_MODE_BACK_BIT
        }
    }
}


#[derive(Debug)]
pub struct ManagedPipeline {

    context: Arc<VulkanContext>,

    pipeline: Pipeline,
    shader_modules: Vec<VkShaderModule>

}

impl ManagedPipeline {

    pub fn new(context: Arc<VulkanContext>, layout: &ManagedPipelineLayout, description: &ManagedPipelineDescription) -> Result<Self, VkError> {

        // Create shader modules
        let shader_modules = description.shaders.iter().map(|(source_path, stage)| {
            VkShaderModule::new(&context.vulkan(), &context.device(), ShaderModuleDescription {
                source_path, stage: *stage
            })
        }).collect::<Result<Vec<VkShaderModule>, VkError>>()?;

        let mut pipeline_description = ManagedPipeline::create_pipeline_description(&description);
        pipeline_description.shader_modules = shader_modules.as_slice();

        let pipeline = Pipeline::new(&context.vulkan(), &context.device(), layout.pipeline_layout(), &pipeline_description)?;

        Ok(Self {
            context: context.clone(),
            pipeline,
            shader_modules
        })

    }

    pub fn pipeline(&self) -> &Pipeline {
        &self.pipeline
    }

    pub fn destroy(&self) {

        self.shader_modules.iter().for_each(|shader_module| {
            shader_module.destroy(&self.context.vulkan(), &self.context.device());
        });

        self.pipeline.destroy(&self.context.vulkan(), &self.context.device());

    }

}

impl ManagedPipeline {

    fn create_pipeline_description<'a>(description: &'a ManagedPipelineDescription<'a>) -> PipelineDescription<'a> {
        let mut pipeline_description = PipelineDescription {
            extent: description.extent,
            vertex_input_binding_description: description.vertex_input_binding_description,
            vertex_input_attribute_description: description.vertex_input_attribute_description,
            color_blend_attachment_states: description.color_blend_attachment_states,
            dynamic_states: description.dynamic_states,
            rendering_color_attachment_formats: description.rendering_color_attachment_formats,
            rendering_depth_attachment_format: description.rendering_depth_attachment_format,
            rendering_stencil_attachment_format: description.rendering_stencil_attachment_format,
            rasterization_culling: description.cull_mode,
            ..Default::default()
        };

        if description.rendering_depth_attachment_format != VkFormat::VK_FORMAT_UNDEFINED {
            pipeline_description.depth_test_enable = true;
            pipeline_description.depth_write_enable = description.depth_write_enable;
            pipeline_description.depth_compare_op = VkCompareOp::VK_COMPARE_OP_LESS;
        }

        pipeline_description

    }

}