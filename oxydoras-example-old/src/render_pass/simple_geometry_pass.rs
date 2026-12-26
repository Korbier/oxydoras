use std::mem::offset_of;
use std::sync::Arc;
use oxydoras_core::common::error::CoreError;
use oxydoras_core::engine::services::asset_service::assets::mesh::Vertex;
use oxydoras_core::engine::services::renderer_service::gpu_resource_manager::gpu_resource_manager::GpuResourceManager;
use oxydoras_core::engine::services::renderer_service::render_graph::pass::{AttachmentAccess, Pass, PassAttachment, PassContext, PassResource};
use oxydoras_core::engine::services::renderer_service::render_graph::render_graph_registry::RenderGraphRegistry;
use crate::frame_uniform::FrameUniform;
use oxydoras_core::engine::services::renderer_service::uniforms::uniform_globals::UniformGlobals;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkFormat, VkIndexType, VkVertexInputRate};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_flags::VkShaderStageFlags;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_pipeline_color_blend_attachment_state::VkPipelineColorBlendAttachmentState;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_pipeline_vertex_input_state_create_info::{VkVertexInputAttributeDescription, VkVertexInputBindingDescription};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::{VkExtent2D, VkPushConstantRange};
use oxydoras_vulkan::binding::vk_vulkan_1_3::vk_rendering_attachment_info::VkRenderingAttachmentInfo;
use oxydoras_vulkan::engine::image::image_view_resource_trait::ImageViewResourceTrait;
use oxydoras_vulkan::engine::pipeline::managed_pipeline::{ManagedPipeline, ManagedPipelineDescription};
use oxydoras_vulkan::engine::pipeline::managed_pipeline_layout::{ManagedPipelineLayout, ManagedPipelineLayoutDescription};
use oxydoras_vulkan::engine::vulkan_context::VulkanContext;
use oxydoras_vulkan::errors::vk_error::VkError;
use oxydoras_vulkan::wrappers::descriptor_set_layout::DescriptorSetLayout;
use crate::exemple_push_constants::PushConstants;

pub const SHADER_VERTEX: &str = "./oxydoras-example/resources/simple_geometry_pass/shader.vert.spv";
pub const SHADER_FRAGMENT: &str = "./oxydoras-example/resources/simple_geometry_pass/shader.frag.spv";

pub struct SimpleGeometryPass {

    output_attachment: PassResource,
    depth_attachment: PassResource,

    pipeline: ManagedPipeline,
    pipeline_layout: ManagedPipelineLayout,
    writes: Vec<PassAttachment>,

}

impl SimpleGeometryPass {

    pub fn new(
        vulkan_context: Arc<VulkanContext>,
        gpu_resource_manager: &GpuResourceManager,
        uniform_globals: &FrameUniform<UniformGlobals>,
        depth_attachment: PassResource,
        output_attachment: PassResource,
    ) -> Result<Self, CoreError> {

        let pipeline_layout = Self::create_pipeline_layout(
            vulkan_context.clone(), &[
                gpu_resource_manager.layout(),
                uniform_globals.layout(),
            ]).map_err(CoreError::VulkanError)?;

        let pipeline = Self::create_pipeline(vulkan_context.clone(), &pipeline_layout, depth_attachment, output_attachment).map_err(CoreError::VulkanError)?;

        Ok(Self {
            depth_attachment,
            output_attachment,
            pipeline,
            pipeline_layout,
            writes: vec![
                PassAttachment { resource: output_attachment.id, access: if output_attachment.is_swapchain() {AttachmentAccess::Present} else {AttachmentAccess::ColorWrite} },
                PassAttachment { resource: depth_attachment.id, access: AttachmentAccess::DepthWrite },
            ],
        })

    }

    fn create_pipeline_layout(vulkan_context: Arc<VulkanContext>, layout: &[&DescriptorSetLayout]) -> Result<ManagedPipelineLayout, VkError> {
        ManagedPipelineLayout::new(vulkan_context.clone(), &ManagedPipelineLayoutDescription {
            set_layouts: layout.iter().map(|l| l.handle()).collect::<Vec<_>>().as_slice(),
            push_constant_ranges: &[
                VkPushConstantRange {
                    stage_flags: VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT | VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT,
                    offset: 0,
                    size: size_of::<PushConstants>() as u32
                }
            ]
        })
    }

    fn create_pipeline(vulkan_context: Arc<VulkanContext>, layout: &ManagedPipelineLayout, depth_attachment: PassResource, output: PassResource) -> Result<ManagedPipeline, VkError> {
        ManagedPipeline::new(vulkan_context.clone(), layout, &ManagedPipelineDescription {
            extent: vulkan_context.swap_chain().extent2d().clone(),
            shaders: vec![
                (SHADER_VERTEX, VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT),
                (SHADER_FRAGMENT, VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT)
            ],
            color_blend_attachment_states: &[VkPipelineColorBlendAttachmentState::default()],
            rendering_depth_attachment_format: depth_attachment.format,
            rendering_color_attachment_formats: &[output.format],
            vertex_input_binding_description: &[
                VkVertexInputBindingDescription {
                    binding: 0,
                    stride: size_of::<Vertex>() as _,
                    input_rate: VkVertexInputRate::VK_VERTEX_INPUT_RATE_VERTEX
                }
            ],
            vertex_input_attribute_description: &[
                VkVertexInputAttributeDescription::new(0, 0, VkFormat::VK_FORMAT_R32G32B32A32_SFLOAT, offset_of!(Vertex, position) as _),
                VkVertexInputAttributeDescription::new(0, 1, VkFormat::VK_FORMAT_R32G32B32A32_SFLOAT, offset_of!(Vertex, texture) as _)
            ],
            ..Default::default()
        })
    }

}

impl Pass for SimpleGeometryPass {

    fn name(&self) -> &'static str {
        "geometry"
    }

    fn writes(&self) -> &[PassAttachment] {
        &self.writes
    }

    fn execute(&mut self, ctx: &mut PassContext) -> Result<(), CoreError> {

        let swap_chain = ctx.vk_context.swap_chain();
        let extent2d = swap_chain.extent2d();

        let depth_attachment =  VkRenderingAttachmentInfo::depth(ctx.render_graph_registry.get(self.depth_attachment, ctx.frame_index).image_view().handle());
        let color_attachment = if self.output_attachment.is_swapchain() {
            VkRenderingAttachmentInfo::color(swap_chain.image(ctx.image_index as _).image_view().handle(), [0.0,0.0,0.0,1.0])
        } else {
            VkRenderingAttachmentInfo::color(ctx.render_graph_registry.get_from_id(self.output_attachment.id, ctx.frame_index).image_view().handle(), [0.0,0.0,0.0,1.0])
        };

        let scene_view = ctx.frame_context.scene_views.first().unwrap();

        ctx.command_buffer.begin_rendering(extent2d, Some(depth_attachment), &[color_attachment]);

        ctx.command_buffer.bind_graphic_pipeline(&self.pipeline);
        ctx.gpu_resource_manager.bind(ctx.command_buffer, &self.pipeline_layout, 0);
        let uniform_globals = ctx
            .renderer_resource
            .get::<FrameUniform<UniformGlobals>>()
            .ok_or_else(|| CoreError::GenericError("UniformGlobals absent des ressources du renderer".into()))?;
        uniform_globals.bind(ctx.command_buffer, &self.pipeline_layout, 1);
        ctx.command_buffer.set_viewport_and_scissor(extent2d);

        for model_object in &scene_view.models {

            if let Some(cpu_model) = ctx.asset_service.model(&model_object.model) {

                for mesh_handle in &cpu_model.meshes {

                    let cpu_mesh = ctx.asset_service.mesh(mesh_handle);
                    let material_handle = cpu_mesh.and_then(|m| m.material_handle).unwrap();

                    ctx.gpu_resource_manager.request_mesh(mesh_handle.clone());
                    ctx.gpu_resource_manager.request_material(material_handle.clone());

                    if let Some(draw) = ctx.gpu_resource_manager.draw_resources(ctx.asset_service, mesh_handle) {
                        ctx.command_buffer.bind_vertex_buffer(0, 1, &[draw.mesh.vertex_buffer.handle()], &[0]);
                        ctx.command_buffer.bind_index_buffer(draw.mesh.index_buffer.handle(), 0, VkIndexType::VK_INDEX_TYPE_UINT32);
                        ctx.command_buffer.push_constants(self.pipeline_layout.pipeline_layout().handle(), VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT | VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT, 0, &[PushConstants {
                            model_matrix: model_object.transform,
                            material_index: draw.material_index,
                        }]);
                        ctx.command_buffer.draw_indexed(draw.mesh.index_count, 1, 0, 0, 0);
                    }
                }
            }
        }

        ctx.command_buffer.end_rendering();

        Ok(())

    }

    fn destroy(&mut self, _vk_context: Arc<VulkanContext>) {
        self.pipeline.destroy();
        self.pipeline_layout.destroy();
    }

    fn resize(&mut self, vk_context: Arc<VulkanContext>, render_graph_registry: &RenderGraphRegistry, new_extent: &VkExtent2D) -> Result<(), CoreError> {
        let _ = (vk_context, render_graph_registry, new_extent);
        // TODO: recréer le pipeline avec le nouvel extent si nécessaire.
        Ok(())
    }

}
