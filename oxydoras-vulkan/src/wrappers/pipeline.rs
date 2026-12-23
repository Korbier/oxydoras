use std::sync::Arc;
use crate::binding::vk_vulkan_1_0::vk_constants::{VkCompareOp, VkDynamicState, VkFormat};
use crate::binding::vk_vulkan_1_0::vk_flags::VkCullModeFlags;
use crate::binding::vk_vulkan_1_0::vk_graphics_pipeline_create_info::VkGraphicsPipelineCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_pipeline_color_blend_attachment_state::VkPipelineColorBlendAttachmentState;
use crate::binding::vk_vulkan_1_0::vk_pipeline_color_blend_state_create_info::VkPipelineColorBlendStateCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_pipeline_depth_stencil_state_create_info::VkPipelineDepthStencilStateCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_pipeline_dynamic_state_create_info::VkPipelineDynamicStateCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_pipeline_input_assembly_state_create_info::VkPipelineInputAssemblyStateCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_pipeline_multisample_state_create_info::VkPipelineMultisampleStateCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_pipeline_rasterization_state_create_info::VkPipelineRasterizationStateCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_pipeline_shader_stage_create_info::VkPipelineShaderStageCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_pipeline_vertex_input_state_create_info::{VkPipelineVertexInputStateCreateInfo, VkVertexInputAttributeDescription, VkVertexInputBindingDescription};
use crate::binding::vk_vulkan_1_0::vk_pipeline_viewport_state_create_info::VkPipelineViewportStateCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_types::{VkBool32, VkExtent2D, VkRect2D, VkViewport};
use crate::binding::vk_vulkan_1_3::vk_pipeline_rendering_create_info::VkPipelineRenderingCreateInfo;
use crate::errors::vk_error::VkError;
use crate::wrappers::device::RawDevice;
use crate::wrappers::pipeline_layout::RawPipelineLayout;
use crate::wrappers::shader_module::RawShaderModule;

#[derive(Debug)]
pub struct RawPipelineDescription<'a> {
    pub extent: VkExtent2D,

    pub shader_modules: &'a [&'a RawShaderModule],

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

    pub rasterization_culling: VkCullModeFlags,
}

impl Default for RawPipelineDescription<'_> {
    fn default() -> Self {
        let default_depth_info = VkPipelineDepthStencilStateCreateInfo::default();

        RawPipelineDescription {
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
            rasterization_culling: VkCullModeFlags::VK_CULL_MODE_BACK_BIT,
        }
    }
}

#[derive(Debug)]
pub struct RawPipeline {
    pub(crate) vk_handle: VkNonDispatchableHandle,
    device: Arc<RawDevice>,
}

/// Wrapper pattern
///
/// new(...)
///     Creates the Vulkan object.
///
/// handle()
///     Returns the underlying Vulkan handle.
impl RawPipeline {
    pub fn new(device: &Arc<RawDevice>, pipeline_layout: &RawPipelineLayout, description: &RawPipelineDescription) -> Result<Self, VkError> {
        // Une variable par structure : `create_info` ne garde que leur adresse, elles doivent donc vivre jusqu'à la création.
        let shader_stages = RawPipeline::create_shader_stages_create_info(description);
        let vertex_input_state = RawPipeline::create_pipeline_vertex_input_state_create_info(description);
        let input_assembly_state = VkPipelineInputAssemblyStateCreateInfo::default();
        let viewport = VkViewport::from(&description.extent);
        let scissor = VkRect2D::new(&description.extent);
        let viewport_state = VkPipelineViewportStateCreateInfo::new(&viewport, &scissor);
        let rasterization_state = RawPipeline::create_pipeline_rasterization_state_create_info(description);
        let multisample_state = VkPipelineMultisampleStateCreateInfo::default();
        let depth_stencil_state = RawPipeline::create_pipeline_depth_stencil_state_create_info(description);
        let color_blend_state = RawPipeline::create_pipeline_color_blend_state_create_info(description);
        let dynamic_state = RawPipeline::create_pipeline_dynamic_state_create_info(description);

        // Dynamic rendering : cette structure remplace le render pass, qui reste nul.
        let mut rendering = RawPipeline::create_pipeline_rendering_create_info(description);

        let create_info = VkGraphicsPipelineCreateInfo::default()
            .layout(pipeline_layout.handle())
            .stages(&shader_stages)
            .vertex_input_state(&vertex_input_state)
            .input_assembly_state(&input_assembly_state)
            .viewport_state(&viewport_state)
            .rasterization_state(&rasterization_state)
            .multisample_state(&multisample_state)
            .depth_stencil_state(&depth_stencil_state)
            .color_blend_state(&color_blend_state)
            .dynamic_state(&dynamic_state)
            .push_next(&mut rendering);

        let mut pipelines = [VkNonDispatchableHandle::default()];

        // SAFETY: le device est valide, et la description ne contient que des données qui vivent jusqu'à la fin de l'appel.
        unsafe { device.vulkan().v1_0().vk_create_graphics_pipelines(&device.vk_handle, VkNonDispatchableHandle::null(), &[create_info], &mut pipelines) }.into_result()?;

        Ok(Self { vk_handle: pipelines[0], device: Arc::clone(device) })
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle
    }
}

impl Drop for RawPipeline {
    fn drop(&mut self) {
        // SAFETY: le handle vient de `new`, et `Drop` ne passe qu'une fois. Le GPU ne doit plus s'en servir : voir `wrappers`.
        unsafe { self.device.vulkan().v1_0().vk_destroy_pipeline(&self.device.vk_handle, self.vk_handle) };
    }
}

impl RawPipeline {
    fn create_shader_stages_create_info(description: &RawPipelineDescription) -> Vec<VkPipelineShaderStageCreateInfo<'static>> {
        description.shader_modules.iter().map(|shader_module| VkPipelineShaderStageCreateInfo::default().stage(shader_module.stage).module(shader_module.handle()).name(c"main")).collect()
    }

    fn create_pipeline_vertex_input_state_create_info<'a>(description: &RawPipelineDescription<'a>) -> VkPipelineVertexInputStateCreateInfo<'a> {
        VkPipelineVertexInputStateCreateInfo::default().vertex_binding_descriptions(description.vertex_input_binding_description).vertex_attribute_descriptions(description.vertex_input_attribute_description)
    }

    fn create_pipeline_rasterization_state_create_info(description: &RawPipelineDescription) -> VkPipelineRasterizationStateCreateInfo {
        VkPipelineRasterizationStateCreateInfo::default().cull_mode(description.rasterization_culling)
    }

    fn create_pipeline_depth_stencil_state_create_info(description: &RawPipelineDescription) -> VkPipelineDepthStencilStateCreateInfo {
        VkPipelineDepthStencilStateCreateInfo::default()
            .depth_test_enable(VkBool32::from_bool(description.depth_test_enable))
            .depth_write_enable(VkBool32::from_bool(description.depth_write_enable))
            .depth_compare_op(description.depth_compare_op)
    }

    fn create_pipeline_color_blend_state_create_info<'a>(description: &RawPipelineDescription<'a>) -> VkPipelineColorBlendStateCreateInfo<'a> {
        VkPipelineColorBlendStateCreateInfo::default().attachments(description.color_blend_attachment_states)
    }

    fn create_pipeline_dynamic_state_create_info<'a>(description: &RawPipelineDescription<'a>) -> VkPipelineDynamicStateCreateInfo<'a> {
        VkPipelineDynamicStateCreateInfo::default().dynamic_states(description.dynamic_states)
    }

    fn create_pipeline_rendering_create_info<'a>(description: &RawPipelineDescription<'a>) -> VkPipelineRenderingCreateInfo<'a> {
        VkPipelineRenderingCreateInfo::default()
            .color_attachment_formats(description.rendering_color_attachment_formats)
            .depth_attachment_format(description.rendering_depth_attachment_format)
            .stencil_attachment_format(description.rendering_stencil_attachment_format)
    }
}
