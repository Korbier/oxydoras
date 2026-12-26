use std::mem::offset_of;
use std::sync::Arc;
use imgui::{Context, DrawCmd, DrawData, DrawIdx, DrawVert, TextureId};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkDescriptorType, VkFormat, VkImageLayout, VkIndexType, VkVertexInputRate};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_flags::{VkCullModeFlags, VkShaderStageFlags};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_pipeline_color_blend_attachment_state::VkPipelineColorBlendAttachmentState;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_pipeline_vertex_input_state_create_info::{VkVertexInputAttributeDescription, VkVertexInputBindingDescription};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::{VkDescriptorPoolSize, VkExtent2D, VkOffset2D, VkPushConstantRange};
use oxydoras_vulkan::binding::vk_vulkan_1_3::vk_rendering_attachment_info::VkRenderingAttachmentInfo;
use oxydoras_vulkan::engine::buffer::buffer_utils::BufferUtils;
use oxydoras_vulkan::engine::descriptor_set::managed_descriptor_pool::{ManagedDescriptorPool, ManagedDescriptorPoolDescription};
use oxydoras_vulkan::engine::descriptor_set::managed_descriptor_set::{LayoutBinding, ManagedDescriptorSet, ManagedDescriptorSetsDescription};
use oxydoras_vulkan::engine::image::image_view_resource_trait::ImageViewResourceTrait;
use oxydoras_vulkan::engine::pipeline::managed_pipeline::{ManagedPipeline, ManagedPipelineDescription};
use oxydoras_vulkan::engine::pipeline::managed_pipeline_layout::{ManagedPipelineLayout, ManagedPipelineLayoutDescription};
use oxydoras_vulkan::engine::vulkan_context::VulkanContext;
use oxydoras_vulkan::errors::vk_error::VkError;
use oxydoras_vulkan::wrappers::buffer::Buffer;
use oxydoras_vulkan::wrappers::descriptor_set_layout::DescriptorSetLayout;
use oxydoras_vulkan::wrappers::sampler::Sampler;
use crate::common::error::CoreError;
use crate::common::resources::Resources;
use crate::engine::services::asset_service::asset_service::AssetService;
use crate::engine::services::asset_service::handles::TextureHandle;
use crate::engine::services::renderer_service::frame_in_flight_manager::FrameInFlightManager;
use crate::engine::services::renderer_service::gpu_resource_manager::gpu_resource::TextureUsage;
use crate::engine::services::renderer_service::gpu_resource_manager::gpu_resource_manager::GpuResourceManager;
use crate::engine::services::renderer_service::render_graph::pass::{AttachmentAccess, Pass, PassAttachment, PassContext, PassResource};
use crate::engine::services::renderer_service::render_graph::render_graph_registry::RenderGraphRegistry;
use crate::engine::services::renderer_service::render_pass::imgui::gui_builders::{GameStateGuiBuilder, RendererGuiBuilder};

const OVERALLOCATION_FACTOR: f64 = 1.5;
const BACKGROUND_SHADER_VERTEX: &'static str = "oxydoras-core/resources/imgui/background.shader.vert.spv";
const BACKGROUND_SHADER_FRAGMENT: &'static str = "oxydoras-core/resources/imgui/background.shader.frag.spv";
const FOREGROUND_SHADER_VERTEX: &'static str = "oxydoras-core/resources/imgui/foreground.shader.vert.spv";
const FOREGROUND_SHADER_FRAGMENT: &'static str = "oxydoras-core/resources/imgui/foreground.shader.frag.spv";

#[repr(C)]
#[derive(Copy, Clone)]
struct ImguiPushConstants {
    scale: [f32; 2],
    translate: [f32; 2],
    texture_index: u32
}

struct ImguiPassFrame {
    vertex_buffer: Buffer,
    vertex_capacity: usize,
    index_buffer: Buffer,
    index_capacity: usize,
}

impl ImguiPassFrame {

    fn empty() -> Self {
        ImguiPassFrame {
            vertex_buffer: Buffer::default(),
            vertex_capacity: 0,
            index_buffer: Buffer::default(),
            index_capacity: 0,
        }
    }

    fn destroy(&self, vulkan_context: Arc<VulkanContext>) {
        if self.vertex_buffer.is_allocated() {
            self.vertex_buffer.destroy(&vulkan_context.vulkan(), &vulkan_context.device());
        }
        if self.index_buffer.is_allocated() {
            self.index_buffer.destroy(&vulkan_context.vulkan(), &vulkan_context.device());
        }
    }

}

pub struct ImguiPass {

    input_attachment: PassResource,
    output_attachment: PassResource,

    reads: Vec<PassAttachment>,
    writes: Vec<PassAttachment>,

    vulkan_context: Arc<VulkanContext>,

    frames: FrameInFlightManager<ImguiPassFrame>,

    background_pipeline: ManagedPipeline,
    background_pipeline_layout: ManagedPipelineLayout,
    background_descriptor_pool: ManagedDescriptorPool,
    background_descriptor_sets: Vec<ManagedDescriptorSet>,
    background_sampler: Sampler,

    foreground_pipeline: ManagedPipeline,
    foreground_pipeline_layout: ManagedPipelineLayout,
    font_atlas_texture_handle: TextureHandle,
    imgui: Context,

    game_state_gui_builder: Option<Box<GameStateGuiBuilder>>,
    gpu_resource_gui_builder: Option<Box<RendererGuiBuilder>>,

    client_context: Resources

}

impl ImguiPass {

    pub fn new(
        vulkan_context: Arc<VulkanContext>,
        render_graph_registry: &RenderGraphRegistry,
        asset_service: &mut AssetService,
        gpu_resource_manager: &mut GpuResourceManager,
        input_attachment: PassResource,
        output_attachment: PassResource,
    ) -> Result<Self, CoreError> {

        render_graph_registry.frames_count();
        render_graph_registry.get(input_attachment, 0);

        let mut imgui = Context::create();
        imgui.set_ini_filename(None);

        let frames = FrameInFlightManager::create(vulkan_context.frames_in_flight() as _, |_| Ok(ImguiPassFrame::empty()))?;

        let foreground_pipeline_layout = ImguiPass::create_foreground_pipeline_layout(&vulkan_context, &gpu_resource_manager.layout())?;
        let foreground_pipeline = ImguiPass::create_foreground_pipeline(&vulkan_context, &foreground_pipeline_layout)?;

        let background_sampler = Sampler::new(vulkan_context.vulkan(), vulkan_context.device())?;
        let background_descriptor_pool = ImguiPass::create_background_descriptor_pool(&vulkan_context, render_graph_registry)?;
        let background_descriptor_sets = ImguiPass::create_background_descriptor_sets(&vulkan_context, &background_descriptor_pool, input_attachment, render_graph_registry, &background_sampler)?;

        let background_pipeline_layout = ImguiPass::create_background_pipeline_layout(&vulkan_context, &background_descriptor_sets[0])?;
        let background_pipeline = ImguiPass::create_background_pipeline(&vulkan_context, &background_pipeline_layout, output_attachment.format)?;

        let font_atlas_texture_handle = ImguiPass::create_font_texture_in_bindless_registry(asset_service, &mut imgui)?;

        //Preload font atlas to gpu
        gpu_resource_manager.request_texture(font_atlas_texture_handle, TextureUsage::ColorTexture);

        Ok(Self {
            vulkan_context: vulkan_context.clone(),
            reads: vec![
                PassAttachment { resource: input_attachment.id, access: AttachmentAccess::ShaderRead },
            ],
            writes: vec![
                PassAttachment { resource: output_attachment.id, access: if output_attachment.is_swapchain() {AttachmentAccess::Present} else {AttachmentAccess::ColorWrite} },
            ],
            frames,
            font_atlas_texture_handle,
            background_descriptor_pool,
            background_descriptor_sets,
            background_pipeline_layout,
            background_pipeline,
            background_sampler,
            foreground_pipeline_layout,
            foreground_pipeline,
            input_attachment,
            output_attachment,
            imgui,
            game_state_gui_builder: None,
            gpu_resource_gui_builder: None,
            client_context: Resources::default(),
        })

    }

    pub fn set_gpu_resource_gui_builder(&mut self, gpu_resource_gui_builder: Box<RendererGuiBuilder>) {
        self.gpu_resource_gui_builder = Some(gpu_resource_gui_builder);
    }

    pub fn set_gamestate_gui_builder(&mut self, gamestate_gui_builder: Box<GameStateGuiBuilder>) {
        self.game_state_gui_builder = Some(gamestate_gui_builder);
    }

}

impl ImguiPass {

    fn create_background_descriptor_sets(
        vulkan_context: &Arc<VulkanContext>,
        descriptor_pool: &ManagedDescriptorPool,
        input_attachment: PassResource,
        render_graph_registry: &RenderGraphRegistry,
        background_sampler: &Sampler
    ) -> Result<Vec<ManagedDescriptorSet>, VkError> {

        let descriptor_sets = (0..render_graph_registry.frames_count()).map(|index| {

            let descriptor_set = ManagedDescriptorSet::new(
                vulkan_context.clone(),
                descriptor_pool,
                &ManagedDescriptorSetsDescription {
                    bindings: &[
                        LayoutBinding::new(0, VkDescriptorType::VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER, VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT ,),
                    ],
                    enable_bindless: false
                }
            ).expect("Failed to create background descriptor set");

            let gpu_image = render_graph_registry.get(input_attachment, index);
            descriptor_set.link_image(0, VkImageLayout::VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL, gpu_image, &background_sampler);

            descriptor_set

        }).collect::<Vec<ManagedDescriptorSet>>();

        Ok(descriptor_sets)

    }

    fn create_background_descriptor_pool(vulkan_context: &Arc<VulkanContext>, render_graph_registry: &RenderGraphRegistry) -> Result<ManagedDescriptorPool, VkError> {
        ManagedDescriptorPool::new(vulkan_context.clone(), &ManagedDescriptorPoolDescription::new(
            render_graph_registry.frames_count() as _,
            vec![
                VkDescriptorPoolSize {
                    descriptor_type: VkDescriptorType::VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER,
                    descriptor_count: render_graph_registry.frames_count() as _,
                },
            ]
        ))
    }

    fn create_background_pipeline(vulkan_context: &Arc<VulkanContext>, layout: &ManagedPipelineLayout, format: VkFormat) -> Result<ManagedPipeline, VkError> {
        ManagedPipeline::new(vulkan_context.clone(), layout, &ManagedPipelineDescription {
            extent: vulkan_context.swap_chain().extent2d().clone(),
            shaders: vec![
                (BACKGROUND_SHADER_VERTEX, VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT),
                (BACKGROUND_SHADER_FRAGMENT, VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT)
            ],
            color_blend_attachment_states: &[VkPipelineColorBlendAttachmentState::default()],
            rendering_color_attachment_formats: &[format],
            ..Default::default()
        })
    }

    fn create_background_pipeline_layout(vulkan_context: &Arc<VulkanContext>, descriptor_set: &ManagedDescriptorSet) -> Result<ManagedPipelineLayout, VkError> {
        ManagedPipelineLayout::new(vulkan_context.clone(), &ManagedPipelineLayoutDescription {
            set_layouts: &[
                descriptor_set.descriptor_set_layout().handle()
            ],
            push_constant_ranges: &[]
        })
    }


}

impl ImguiPass {

    fn create_foreground_pipeline(vulkan_context: &Arc<VulkanContext>, layout: &ManagedPipelineLayout) -> Result<ManagedPipeline, VkError> {
        ManagedPipeline::new(vulkan_context.clone(), layout, &ManagedPipelineDescription {
            extent: vulkan_context.swap_chain().extent2d().clone(),
            shaders: vec![
                (FOREGROUND_SHADER_VERTEX, VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT),
                (FOREGROUND_SHADER_FRAGMENT, VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT)
            ],
            color_blend_attachment_states: &[VkPipelineColorBlendAttachmentState::with_blending()],
            rendering_color_attachment_formats: &[vulkan_context.swap_chain().format()],
            vertex_input_binding_description: &[
                VkVertexInputBindingDescription {
                    binding: 0,
                    stride: size_of::<DrawVert>() as _,
                    input_rate: VkVertexInputRate::VK_VERTEX_INPUT_RATE_VERTEX
                }
            ],
            vertex_input_attribute_description: &[
                VkVertexInputAttributeDescription::new(0, 0, VkFormat::VK_FORMAT_R32G32_SFLOAT, offset_of!(DrawVert, pos) as _),
                VkVertexInputAttributeDescription::new(0, 1, VkFormat::VK_FORMAT_R32G32_SFLOAT, offset_of!(DrawVert, uv) as _),
                VkVertexInputAttributeDescription::new(0, 2, VkFormat::VK_FORMAT_R8G8B8A8_UNORM, offset_of!(DrawVert, col) as _),
            ],
            cull_mode: VkCullModeFlags::VK_CULL_MODE_NONE,
            ..Default::default()
        })
    }

    fn create_foreground_pipeline_layout(vulkan_context: &Arc<VulkanContext>, gpu_manager_descriptor_layout: &DescriptorSetLayout) -> Result<ManagedPipelineLayout, VkError> {
        ManagedPipelineLayout::new(vulkan_context.clone(), &ManagedPipelineLayoutDescription {
            set_layouts: &[
                gpu_manager_descriptor_layout.handle()
            ],
            push_constant_ranges: &[
                VkPushConstantRange {
                    stage_flags: VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT | VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT,
                    offset: 0,
                    size: size_of::<ImguiPushConstants>() as u32
                }
            ]
        })
    }

    fn create_font_texture_in_bindless_registry(asset_service: &mut AssetService, imgui: &mut Context) -> Result<TextureHandle, CoreError> {

        let atlas_texture = imgui.fonts().build_rgba32_texture();

        // Insertion synchrone (pas de passage par le thread de chargement asynchrone) : les
        // pixels sont déjà entièrement générés en RAM par ImGui, donc la texture doit être
        // disponible dès la frame 0 pour que le GpuResourceManager puisse l'uploader immédiatement.
        asset_service.insert_binary_texture(
            atlas_texture.width,
            atlas_texture.height,
            Vec::from(atlas_texture.data),
        )

    }

    /// Grows and re-uploads the vertex/index buffers for `frame_index` if the
    /// current frame's ImGui content no longer fits.
    fn update_buffers(vulkan_context: Arc<VulkanContext>, frame: &mut ImguiPassFrame, draw_data: &DrawData) {

        let vtx_count = draw_data.total_vtx_count as usize;
        let idx_count = draw_data.total_idx_count as usize;

        if vtx_count > frame.vertex_capacity {

            if frame.vertex_capacity > 0 {
                frame.vertex_buffer.destroy(&vulkan_context.vulkan(), &vulkan_context.device());
            }

            let new_capacity = ((vtx_count as f64) * OVERALLOCATION_FACTOR).ceil() as usize;

            if let Ok(mut buffer) = BufferUtils::vertex(&vulkan_context.vulkan(), &vulkan_context.device(), (new_capacity * size_of::<DrawVert>()) as u64) {
                buffer.allocate(&vulkan_context.vulkan(), &vulkan_context.physical_device(), &vulkan_context.device()).expect("An error occured when allocating buffer");
                frame.vertex_buffer = buffer;
                frame.vertex_capacity = new_capacity;
            }

        }

        if idx_count > frame.index_capacity {

            if frame.index_capacity > 0 {
                frame.index_buffer.destroy(&vulkan_context.vulkan(), &vulkan_context.device());
            }

            let new_capacity = ((idx_count as f64) * OVERALLOCATION_FACTOR).ceil() as usize;

            if let Ok(mut buffer) = BufferUtils::index(&vulkan_context.vulkan(), &vulkan_context.device(), (new_capacity * size_of::<DrawIdx>()) as u64) {
                buffer.allocate(&vulkan_context.vulkan(), &vulkan_context.physical_device(), &vulkan_context.device()).expect("An error occured when allocating buffer");
                frame.index_buffer = buffer;
                frame.index_capacity = new_capacity;
            }

        }

        let mut vtx_offset = 0u32;
        let mut idx_offset = 0u32;

        for draw_list in draw_data.draw_lists() {

            let vertices = draw_list.vtx_buffer();
            let indices = draw_list.idx_buffer();

            frame.vertex_buffer.write_at(vtx_offset * size_of::<DrawVert>() as u32, vertices).expect("ImGui vertex buffer must be mapped");
            frame.index_buffer.write_at(idx_offset * size_of::<DrawIdx>() as u32, indices).expect("ImGui index buffer must be mapped");

            vtx_offset += vertices.len() as u32;
            idx_offset += indices.len() as u32;

        }

    }

}

impl Pass for ImguiPass {

    fn name(&self) -> &'static str {
        "imgui_render_pass"
    }

    fn reads(&self) -> &[PassAttachment] {
        &self.reads
    }

    fn writes(&self) -> &[PassAttachment] {
        &self.writes
    }

    fn execute(&mut self, ctx: &mut PassContext) -> Result<(), CoreError> {

        let _timer = ctx.stats_service.scoped_timer("ImguiPass::execute");
        let swap_chain = ctx.vk_context.swap_chain();
        let extent2d = swap_chain.extent2d();
        let background_descriptor_set = &self.background_descriptor_sets[ctx.frame_index];

        let input = &ctx.frame_context.input;

        let color_attachment = if self.output_attachment.is_swapchain() {
            VkRenderingAttachmentInfo::color(swap_chain.image(ctx.image_index as _).image_view().handle(), [0.0, 0.0, 0.0, 1.0])
        } else {
            VkRenderingAttachmentInfo::color(ctx.render_graph_registry.get_from_id(self.output_attachment.id, ctx.frame_index).image_view().handle(), [0.0, 0.0, 0.0, 1.0])
        };

        ctx.command_buffer.begin_rendering(extent2d, None, &[color_attachment]);
        ctx.command_buffer.set_viewport_and_scissor(extent2d);

        //1. Draw background
        ctx.command_buffer.bind_graphic_pipeline(&self.background_pipeline);
        ctx.command_buffer.bind_graphic_descriptor_sets(self.background_pipeline_layout.pipeline_layout().handle(), 0, &[background_descriptor_set.descriptor_set().handle()], &[]);
        ctx.command_buffer.draw(3, 1, 0, 0);

        let has_gui_builder = {
            let frame_context = &ctx.frame_context;
            frame_context.gui_builder.is_some() || self.gpu_resource_gui_builder.is_some()
        };

        //2. Draw ImGui
        if has_gui_builder {
            let io = self.imgui.io_mut();
            io.display_size = [extent2d.width() as f32, extent2d.height() as f32];
            io.delta_time = ctx.frame_context.frame_time.as_secs_f32().max(0.0001);

            // Souris
            io.mouse_pos = [input.mouse_x as f32, input.mouse_y as f32];
            io.mouse_down = input.current_mouse_buttons;
            io.mouse_wheel = input.scroll_delta.1 as f32;
            io.mouse_wheel_h = input.scroll_delta.0 as f32;

            // Clavier & texte
            for &ch in &input.char_events {
                io.add_input_character(ch);
            }

            let font_texture_index = ctx.gpu_resource_manager
                .ready_texture(&self.font_atlas_texture_handle)
                .map(|texture| texture.handle.index);

            let draw_data = {
                let context = &mut self.imgui;
                if let Some(texture_index) = font_texture_index {
                    context.fonts().tex_id = TextureId::new(texture_index as usize);
                }
                let ui = context.new_frame();

                {

                    if let Some(ui_builder) = &self.game_state_gui_builder {
                        ui_builder(&mut self.client_context, &mut ctx.frame_context, ui);
                    }

                    if let Some(ui_builder) = &self.gpu_resource_gui_builder {
                        ui_builder(&mut self.client_context, &ctx.asset_service, &mut ctx.gpu_resource_manager, ui);
                    }
                }

                context.render()
            };

            if draw_data.total_vtx_count != 0
                && draw_data.total_idx_count != 0
                && let Some(texture) = ctx.gpu_resource_manager.ready_texture(&self.font_atlas_texture_handle) {
                let frame = self.frames.current_mut();
                ImguiPass::update_buffers(ctx.vk_context.clone(), frame, draw_data);

                let fb_width = draw_data.display_size[0] * draw_data.framebuffer_scale[0];
                let fb_height = draw_data.display_size[1] * draw_data.framebuffer_scale[1];

                let push_constants = ImguiPushConstants {
                    scale: [2.0 / draw_data.display_size[0], 2.0 / draw_data.display_size[1]],
                    translate: [
                        -1.0 - draw_data.display_pos[0] * (2.0 / draw_data.display_size[0]),
                        -1.0 - draw_data.display_pos[1] * (2.0 / draw_data.display_size[1]),
                    ],
                    texture_index: texture.handle.index
                };

                //if fb_width <= 0.0 || fb_height <= 0.0 {
                //}

                ctx.command_buffer.bind_graphic_pipeline(&self.foreground_pipeline);
                ctx.gpu_resource_manager.bind(ctx.command_buffer, &self.foreground_pipeline_layout, 0);
                ctx.command_buffer.push_constants(self.foreground_pipeline_layout.pipeline_layout().handle(), VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT | VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT, 0, &[push_constants]);
                ctx.command_buffer.bind_vertex_buffer(0, 1, &[frame.vertex_buffer.handle()], &[0]);
                ctx.command_buffer.bind_index_buffer(frame.index_buffer.handle(), 0, VkIndexType::VK_INDEX_TYPE_UINT16);

                let clip_off = draw_data.display_pos;
                let clip_scale = draw_data.framebuffer_scale;

                let mut vertex_base: i32 = 0;
                let mut index_base: u32 = 0;

                for draw_list in draw_data.draw_lists() {
                    for draw_cmd in draw_list.commands() {
                        match draw_cmd {
                            DrawCmd::Elements { count, cmd_params } => {
                                let clip_rect = [
                                    (cmd_params.clip_rect[0] - clip_off[0]) * clip_scale[0],
                                    (cmd_params.clip_rect[1] - clip_off[1]) * clip_scale[1],
                                    (cmd_params.clip_rect[2] - clip_off[0]) * clip_scale[0],
                                    (cmd_params.clip_rect[3] - clip_off[1]) * clip_scale[1],
                                ];

                                if clip_rect[0] >= fb_width || clip_rect[1] >= fb_height || clip_rect[2] < 0.0 || clip_rect[3] < 0.0 {
                                    continue;
                                }

                                let x = clip_rect[0].max(0.0);
                                let y = clip_rect[1].max(0.0);
                                let width = (clip_rect[2] - x).min(fb_width - x).max(0.0);
                                let height = (clip_rect[3] - y).min(fb_height - y).max(0.0);

                                let mut command_push_constants = push_constants;
                                command_push_constants.texture_index = cmd_params.texture_id.id() as u32;
                                ctx.command_buffer.push_constants(
                                    self.foreground_pipeline_layout.pipeline_layout().handle(),
                                    VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT | VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT,
                                    0,
                                    &[command_push_constants],
                                );
                                ctx.command_buffer.set_scissor_rect(VkOffset2D::new(x as u32, y as u32), &VkExtent2D::new(width as u32, height as u32));
                                ctx.command_buffer.draw_indexed(count as u32, 1, index_base + cmd_params.idx_offset as u32, vertex_base + cmd_params.vtx_offset as i32, 0, );
                            }
                            DrawCmd::ResetRenderState => {
                                ctx.command_buffer.bind_graphic_pipeline(&self.foreground_pipeline);
                                ctx.gpu_resource_manager.bind(ctx.command_buffer, &self.foreground_pipeline_layout, 0);
                                ctx.command_buffer.push_constants(
                                    self.foreground_pipeline_layout.pipeline_layout().handle(),
                                    VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT | VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT,
                                    0,
                                    &[push_constants],
                                );
                                ctx.command_buffer.bind_vertex_buffer(0, 1, &[frame.vertex_buffer.handle()], &[0]);
                                ctx.command_buffer.bind_index_buffer(frame.index_buffer.handle(), 0, VkIndexType::VK_INDEX_TYPE_UINT16);
                                ctx.command_buffer.set_viewport_and_scissor(extent2d);
                            }
                            DrawCmd::RawCallback { .. } => {
                                // Custom user callbacks are not supported by this backend.
                            }
                        }
                    }

                    vertex_base += draw_list.vtx_buffer().len() as i32;
                    index_base += draw_list.idx_buffer().len() as u32;
                }
            }
        }

        ctx.command_buffer.end_rendering();

        self.frames.next_frame();

        Ok(())
    }

    fn resize(
        &mut self,
        _vk_context: Arc<VulkanContext>,
        render_graph_registry: &RenderGraphRegistry,
        _new_extent: &VkExtent2D,
    ) -> Result<(), CoreError> {
        for (frame_index, descriptor_set) in self.background_descriptor_sets.iter().enumerate() {
            let input_image = render_graph_registry.get(self.input_attachment, frame_index);
            descriptor_set.link_image(
                0,
                VkImageLayout::VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL,
                input_image,
                &self.background_sampler,
            );
        }
        Ok(())
    }

    fn destroy(&mut self, _vk_context: Arc<VulkanContext>) {

        for frame in &self.frames {
            frame.destroy(self.vulkan_context.clone());
        }

        self.foreground_pipeline.destroy();
        self.foreground_pipeline_layout.destroy();

        self.background_pipeline.destroy();
        self.background_pipeline_layout.destroy();

        self.background_descriptor_sets.iter().for_each(|desc| desc.destroy());
        self.background_descriptor_pool.destroy();

        self.background_sampler.destroy(&self.vulkan_context.vulkan(), &self.vulkan_context.device());

    }

}
