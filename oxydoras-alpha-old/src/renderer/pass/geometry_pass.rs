use std::mem::offset_of;
use std::sync::Arc;
use oxydoras_core::common::error::CoreError;
use oxydoras_core::engine::services::asset_service::assets::mesh::Vertex;
use oxydoras_core::engine::services::renderer_service::render_graph::pass::{AttachmentAccess, Pass, PassAttachment, PassContext, PassResource};
use oxydoras_core::engine::services::renderer_service::uniforms::uniform::Uniform;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkFormat, VkIndexType, VkVertexInputRate};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_draw_indexed_indirect_command::VkDrawIndexedIndirectCommand;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_flags::{VkShaderStageFlags};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_pipeline_color_blend_attachment_state::VkPipelineColorBlendAttachmentState;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_pipeline_vertex_input_state_create_info::{VkVertexInputAttributeDescription, VkVertexInputBindingDescription};
use oxydoras_vulkan::binding::vk_vulkan_1_3::vk_rendering_attachment_info::VkRenderingAttachmentInfo;
use oxydoras_vulkan::engine::command::managed_command_buffer::ManagedCommandBuffer;
use oxydoras_vulkan::engine::image::image_view_resource_trait::ImageViewResourceTrait;
use oxydoras_vulkan::engine::pipeline::managed_pipeline::{ManagedPipeline, ManagedPipelineDescription};
use oxydoras_vulkan::engine::pipeline::managed_pipeline_layout::{ManagedPipelineLayout, ManagedPipelineLayoutDescription};
use oxydoras_vulkan::engine::vulkan_context::VulkanContext;
use oxydoras_vulkan::errors::vk_error::VkError;
use crate::renderer::indirect_drawing::indirect_batch::IndirectBatch;
use crate::renderer::indirect_drawing::indirect_commands::IndirectCommands;
use crate::renderer::pass::geometry::geometry_data::{ OpaqueDraw, TransparentDraw};
use crate::renderer::pass::geometry::geometry_draw_collector::GeometryDrawCollector;
use crate::renderer::pass::geometry::geometry_draw_resolver::GeometryDrawResolver;
use crate::renderer::pass::geometry::resolved_draw::{ResolvedDraw, ResolvedDraws};
use crate::renderer::uniform::joint_uniform::JointUniform;
use crate::renderer::uniform::draw_uniform::{InstanceDrawData, DrawUniform};
use crate::renderer::uniform::light_uniform::LightUniform;
use crate::renderer::uniform::world_uniform::WorldUniform;

pub const SHADER_VERTEX: &str = "./oxydoras-alpha/resources/shader/geometry_shader.vert.spv";
pub const SHADER_FRAGMENT: &str = "./oxydoras-alpha/resources/shader/geometry_shader.frag.spv";

/// Valeur de `DrawData::joint_offset` pour un mesh non skinné.
pub const NOT_SKINNED: u32 = u32::MAX;

const ENABLE_MULTI_DRAW_INDIRECT: bool = true;

pub struct GeometryPass {
    output_attachment: PassResource,
    depth_attachment: PassResource,
    pipeline: ManagedPipeline,
    transparent_pipeline: ManagedPipeline,
    pipeline_layout: ManagedPipelineLayout,
    writes: Vec<PassAttachment>,
    opaque_draws: Vec<OpaqueDraw>,
    transparent_draws: Vec<TransparentDraw>,
    resolved_draws: ResolvedDraws,
    draw_data: Vec<InstanceDrawData>,
    supports_multi_draw_indirect: bool,
    max_draw_indirect_count: u32,
}

impl GeometryPass {

    pub fn new(
        vulkan_context: Arc<VulkanContext>,
        output_attachment: PassResource,
        depth_attachment: PassResource,
        provided_layout: &[VkNonDispatchableHandle]
    ) -> Result<Self, CoreError> {

        let pipeline_layout = GeometryPass::create_pipeline_layout(vulkan_context.clone(), provided_layout)?;
        let pipeline = GeometryPass::create_pipeline(vulkan_context.clone(), &pipeline_layout, output_attachment, depth_attachment, false)?;
        let transparent_pipeline = GeometryPass::create_pipeline(vulkan_context.clone(), &pipeline_layout, output_attachment, depth_attachment, true)?;
        let physical_device = vulkan_context.physical_device();
        let features = physical_device.features();
        let supports_multi_draw_indirect = features.multi_draw_indirect.as_bool() && features.draw_indirect_first_instance.as_bool();
        let max_draw_indirect_count = physical_device.properties().limits.max_draw_indirect_count;

        Ok(Self {
            output_attachment,
            depth_attachment,
            pipeline,
            transparent_pipeline,
            pipeline_layout,
            opaque_draws: Vec::new(),
            transparent_draws: Vec::new(),
            resolved_draws: ResolvedDraws::new(),
            draw_data: Vec::new(),
            supports_multi_draw_indirect,
            max_draw_indirect_count,
            writes: vec! [
                PassAttachment { resource: output_attachment.id, access: if output_attachment.is_swapchain() {AttachmentAccess::Present} else {AttachmentAccess::ColorWrite} },
                PassAttachment { resource: depth_attachment.id, access: AttachmentAccess::DepthWrite },
            ]
        })
    }

}

impl GeometryPass {

    fn bind_draw(&self, command_buffer: &ManagedCommandBuffer, draw: &ResolvedDraw) {
        command_buffer.bind_vertex_buffer(0, 1, &[draw.vertex_buffer], &[0]);
        command_buffer.bind_index_buffer(draw.index_buffer, 0, VkIndexType::VK_INDEX_TYPE_UINT32);
    }

    fn append_indirect_draws(draws: &[ResolvedDraw], commands: &mut IndirectCommands, batches: &mut Vec<IndirectBatch>,) -> Result<(), CoreError> {

        for draw in draws {

            let first_command = commands.len();

            commands.push(VkDrawIndexedIndirectCommand {
                index_count: draw.index_count,
                instance_count: 1,
                first_index: draw.first_index,
                vertex_offset: draw.vertex_offset,
                first_instance: draw.draw_data_index,
            });

            if let Some(batch) = batches.last_mut() {
                let expected_next = batch.first_command.checked_add(batch.draw_count as usize).ok_or_else(|| CoreError::GenericError("Indirect batch range overflow".into()))?;
                if batch.vertex_buffer == draw.vertex_buffer
                    && batch.index_buffer == draw.index_buffer
                    && expected_next == first_command
                {
                    batch.draw_count = batch.draw_count
                        .checked_add(1)
                        .ok_or_else(|| CoreError::GenericError("Indirect batch is too large".into()))?;
                    continue;
                }
            }

            batches.push(IndirectBatch {
                vertex_buffer: draw.vertex_buffer,
                index_buffer: draw.index_buffer,
                first_command,
                draw_count: 1,
            });
        }

        Ok(())

    }

    fn record_indirect_batches(
        command_buffer: &ManagedCommandBuffer,
        indirect_buffer: VkNonDispatchableHandle,
        batches: &[IndirectBatch],
        max_draw_count: u32,
    ) -> Result<(), CoreError> {
        let stride = u32::try_from(size_of::<VkDrawIndexedIndirectCommand>())
            .map_err(|_| CoreError::GenericError("Indirect command stride is too large".into()))?;

        for batch in batches {
            command_buffer.bind_vertex_buffer(0, 1, &[batch.vertex_buffer], &[0]);
            command_buffer.bind_index_buffer(batch.index_buffer, 0, VkIndexType::VK_INDEX_TYPE_UINT32);

            let mut first_command = batch.first_command;
            let mut remaining = batch.draw_count;
            while remaining > 0 {
                let draw_count = remaining.min(max_draw_count);
                let byte_offset = first_command
                    .checked_mul(size_of::<VkDrawIndexedIndirectCommand>())
                    .and_then(|offset| u64::try_from(offset).ok())
                    .ok_or_else(|| CoreError::GenericError("Indirect command offset overflow".into()))?;
                command_buffer.draw_indexed_indirect(indirect_buffer, byte_offset, draw_count, stride);
                first_command += draw_count as usize;
                remaining -= draw_count;
            }
        }

        Ok(())
    }

    fn create_pipeline_layout(vulkan_context: Arc<VulkanContext>, provided_layout: &[VkNonDispatchableHandle]) -> Result<ManagedPipelineLayout, VkError> {
        ManagedPipelineLayout::new(vulkan_context.clone(), &ManagedPipelineLayoutDescription {
            set_layouts: provided_layout,
            push_constant_ranges: &[],
        })
    }

    fn create_pipeline(vulkan_context: Arc<VulkanContext>, layout: &ManagedPipelineLayout, output: PassResource, depth_attachment: PassResource, transparent: bool) -> Result<ManagedPipeline, VkError> {
        let color_blend_attachment = if transparent {
            VkPipelineColorBlendAttachmentState::with_blending()
        } else {
            VkPipelineColorBlendAttachmentState::default()
        };
        ManagedPipeline::new(vulkan_context.clone(), layout, &ManagedPipelineDescription {
            extent: vulkan_context.swap_chain().extent2d().clone(),
            shaders: vec![
                (SHADER_VERTEX, VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT),
                (SHADER_FRAGMENT, VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT)
            ],
            color_blend_attachment_states: &[color_blend_attachment],
            rendering_depth_attachment_format: depth_attachment.format,
            rendering_color_attachment_formats: &[output.format],
            depth_write_enable: !transparent,
            vertex_input_binding_description: &[
                VkVertexInputBindingDescription {
                    binding: 0,
                    stride: size_of::<Vertex>() as _,
                    input_rate: VkVertexInputRate::VK_VERTEX_INPUT_RATE_VERTEX
                }
            ],
            vertex_input_attribute_description: &[
                VkVertexInputAttributeDescription::new(0, 0, VkFormat::VK_FORMAT_R32G32B32A32_SFLOAT, offset_of!(Vertex, position) as _),
                VkVertexInputAttributeDescription::new(0, 1, VkFormat::VK_FORMAT_R32G32B32A32_SFLOAT, offset_of!(Vertex, normal) as _),
                VkVertexInputAttributeDescription::new(0, 2, VkFormat::VK_FORMAT_R32G32B32A32_SFLOAT, offset_of!(Vertex, texture) as _),
                VkVertexInputAttributeDescription::new(0, 3, VkFormat::VK_FORMAT_R32G32B32A32_SFLOAT, offset_of!(Vertex, tangent) as _),
                VkVertexInputAttributeDescription::new(0, 4, VkFormat::VK_FORMAT_R32G32B32A32_UINT, offset_of!(Vertex, joints) as _),
                VkVertexInputAttributeDescription::new(0, 5, VkFormat::VK_FORMAT_R32G32B32A32_SFLOAT, offset_of!(Vertex, weights) as _)
            ],
            ..Default::default()
        })
    }

}

impl Pass for GeometryPass {

    fn name(&self) -> &'static str {
        "alpha_geometry"
    }

    fn writes(&self) -> &[PassAttachment] {
        &self.writes
    }

    fn destroy(&mut self, _: Arc<VulkanContext>) {
        self.pipeline.destroy();
        self.transparent_pipeline.destroy();
        self.pipeline_layout.destroy();
    }

    fn execute(&mut self, ctx: &mut PassContext) -> Result<(), CoreError> {

        let _timer = ctx.stats_service.scoped_timer("GeometryPass::execute");

        {//Meshes -> Draws

            self.opaque_draws.clear();
            self.transparent_draws.clear();

            let _timer = ctx.stats_service.scoped_timer("GeometryPass::collect-draws");

            let scene_view = ctx.frame_context.scene_views.first().unwrap();
            let joint_data = ctx.renderer_resource.get::<JointUniform>().ok_or_else(|| CoreError::GenericError("No joint data".into()))?;

            (self.opaque_draws, self.transparent_draws) = GeometryDrawCollector::collect_draw_data(ctx.asset_service, ctx.gpu_resource_manager, scene_view, joint_data)?;

        }

        {//Draws -> Resolved Draws

            self.resolved_draws.clear();
            self.draw_data.clear();

            let _timer = ctx.stats_service.scoped_timer("GeometryPass::resolve-opaques-resources");

            let (mut local_draw_data, mut local_resolved_draws) = GeometryDrawResolver::resolve_draws(ctx.gpu_resource_manager, self.opaque_draws.iter().map(|o| &o.data))?;
            self.draw_data.append(&mut local_draw_data);
            self.resolved_draws.append_opaques(&mut local_resolved_draws);

            let _timer = ctx.stats_service.scoped_timer("GeometryPass::resolve-transparents-resources");

            let (mut local_draw_data, mut local_resolved_draws) = GeometryDrawResolver::resolve_draws(ctx.gpu_resource_manager, self.transparent_draws.iter().map(|o| &o.data))?;
            self.draw_data.append(&mut local_draw_data);
            self.resolved_draws.append_transparents(&mut local_resolved_draws);

        }

        self.begin_rendering(ctx, &self.draw_data)?;

        /* Opaque drawing */
        ctx.command_buffer.bind_graphic_pipeline(&self.pipeline);

        let use_multi_draw_indirect = ENABLE_MULTI_DRAW_INDIRECT && self.supports_multi_draw_indirect && self.max_draw_indirect_count > 1;
        if use_multi_draw_indirect {

            let indirect_commands = ctx.renderer_resource.get_mut::<IndirectCommands>().expect("IndirectBuffer manquant dans les ressources de la frame");

            let (indirect_buffer_handle, opaque_indirect_batches, transparent_indirect_batches) = Self::generate_indirect_commands_and_batches(
                indirect_commands,
                &self.resolved_draws,
            )?;

            if let Some(indirect_buffer) = indirect_buffer_handle {
                {
                    let _timer = ctx.stats_service.scoped_timer("GeometryPass::record-opaque-indirect-commands");
                    Self::record_indirect_batches(ctx.command_buffer, indirect_buffer, opaque_indirect_batches.as_slice(), self.max_draw_indirect_count,)?;
                }
                {
                    let _timer = ctx.stats_service.scoped_timer("GeometryPass::record-transparent-indirect-commands");
                    Self::record_indirect_batches(ctx.command_buffer, indirect_buffer, transparent_indirect_batches.as_slice(), self.max_draw_indirect_count, )?;
                }
            }

        } else {
            {
                let _timer = ctx.stats_service.scoped_timer("GeometryPass::record-opaque-direct-commands");
                for draw in &self.resolved_draws.opaques {
                    self.bind_draw(ctx.command_buffer, draw);
                    ctx.command_buffer.draw_indexed(draw.index_count, 1, draw.first_index, draw.vertex_offset, draw.draw_data_index,);
                }
            }
            {
                let _timer = ctx.stats_service.scoped_timer("GeometryPass::record-transparent-direct-commands");
                for draw in &self.resolved_draws.transparents {
                    self.bind_draw(ctx.command_buffer, draw);
                    ctx.command_buffer.draw_indexed(draw.index_count, 1, draw.first_index, draw.vertex_offset, draw.draw_data_index,);
                }
            }
        }

        ctx.command_buffer.end_rendering();

        Ok(())

    }

}

impl GeometryPass {

    fn begin_rendering(&self, context: &mut PassContext, draw_data: &Vec<InstanceDrawData>) -> Result<(), CoreError> {

        context.renderer_resource
            .get_mut::<DrawUniform>()
            .ok_or_else(|| CoreError::GenericError("No draw data".into()))?
            .update(draw_data)?;

        let world_data = context.renderer_resource.get::<WorldUniform>().ok_or_else(|| CoreError::GenericError("No world data".into()))?;
        let light_data = context.renderer_resource.get::<LightUniform>().ok_or_else(|| CoreError::GenericError("No light data".into()))?;
        let joint_data = context.renderer_resource.get::<JointUniform>().ok_or_else(|| CoreError::GenericError("No joint data".into()))?;
        let draw_data = context.renderer_resource.get::<DrawUniform>().ok_or_else(|| CoreError::GenericError("No draw data".into()))?;

        {
            let swap_chain = context.vk_context.swap_chain();
            let extent2d = swap_chain.extent2d();

            let depth_attachment = VkRenderingAttachmentInfo::depth(context.render_graph_registry.get(self.depth_attachment, context.frame_index).image_view().handle());
            let color_attachment = if self.output_attachment.is_swapchain() {
                VkRenderingAttachmentInfo::color(swap_chain.image(context.image_index as _).image_view().handle(), [0.0, 0.0, 0.0, 1.0])
            } else {
                VkRenderingAttachmentInfo::color(context.render_graph_registry.get_from_id(self.output_attachment.id, context.frame_index).image_view().handle(), [0.0, 0.0, 0.0, 1.0])
            };

            context.command_buffer.begin_rendering(extent2d, Some(depth_attachment), &[color_attachment]);
            context.gpu_resource_manager.bind(context.command_buffer, &self.pipeline_layout, 0);

            context.command_buffer.bind_graphic_descriptor_sets(
                self.pipeline_layout.pipeline_layout().handle(), 1,
                &[
                    world_data.descriptor_set().handle(),
                    light_data.descriptor_set().handle(),
                    joint_data.descriptor_set().handle(),
                    draw_data.descriptor_set().handle(),
                ],
                &[]
            );

            context.command_buffer.set_viewport_and_scissor(extent2d);

        }

        Ok(())

    }

    fn generate_indirect_commands_and_batches(mut indirect_commands: &mut IndirectCommands, resolved_draws: &ResolvedDraws,) -> Result<(Option<VkNonDispatchableHandle>, Vec<IndirectBatch>, Vec<IndirectBatch>), CoreError> {

        let mut opaque_indirect_batches: Vec<IndirectBatch> = Vec::new();
        let mut transparent_indirect_batches: Vec<IndirectBatch> = Vec::new();

        indirect_commands.clear();

        Self::append_indirect_draws(resolved_draws.opaques.as_slice(), &mut indirect_commands, &mut opaque_indirect_batches)?;
        Self::append_indirect_draws(resolved_draws.transparents.as_slice(), &mut indirect_commands, &mut transparent_indirect_batches)?;

        if indirect_commands.is_empty() {
            Ok((None, opaque_indirect_batches, transparent_indirect_batches))
        } else {
            indirect_commands.write()?;
            Ok((
                Some(indirect_commands.handle()),
                opaque_indirect_batches,
                transparent_indirect_batches
            ))
        }

    }

}
