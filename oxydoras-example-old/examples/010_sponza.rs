use std::mem::offset_of;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;
use glam::{Mat4};
use tracing::{Level};
use tracing_subscriber::{filter, fmt};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use oxydoras_core::application::application::Application;
use oxydoras_core::common::error::CoreError;
use oxydoras_core::engine::engine_context::EngineContext;
use oxydoras_core::engine::services::asset_service::asset_service::AssetService;
use oxydoras_core::engine::services::asset_service::assets::mesh::Vertex;
use oxydoras_core::engine::services::renderer_service::frame_in_flight_manager::FrameInFlightManager;
use oxydoras_core::engine::services::renderer_service::gpu_resource_manager::gpu_resource_manager::GpuResourceManager;
use oxydoras_core::engine::services::renderer_service::renderer_trait::RendererTrait;
use oxydoras_core::frame::frame_context::FrameContext;
use oxydoras_vulkan::engine::vulkan_context::VulkanContext;
use oxydoras_core::engine::services::renderer_service::renderer_resource::RendererResource;
use oxydoras_core::engine::services::renderer_service::uniforms::uniform_globals::UniformGlobals;
use oxydoras_core::game_state::game_state::GameState;
use oxydoras_core::game_state::scene::scene::{Scene, SceneDescription};
use oxydoras_example::example_renderer_helper::RendererHelper;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkFormat, VkImageLayout, VkIndexType, VkVertexInputRate};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_flags::VkShaderStageFlags;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_pipeline_color_blend_attachment_state::VkPipelineColorBlendAttachmentState;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_pipeline_vertex_input_state_create_info::{VkVertexInputAttributeDescription, VkVertexInputBindingDescription};
use oxydoras_vulkan::binding::vk_vulkan_1_3::vk_rendering_attachment_info::VkRenderingAttachmentInfo;
use oxydoras_vulkan::engine::descriptor_set::managed_descriptor_pool::{ManagedDescriptorPool, ManagedDescriptorPoolDescription};
use oxydoras_example::frame_uniform::FrameUniform;
use oxydoras_core::engine::services::stat_service::stat_service::StatsService;
use oxydoras_core::game_state::scene::controller::fps_camera_controller::FpsCameraController;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::{VkExtent2D, VkPushConstantRange};
use oxydoras_vulkan::engine::pipeline::managed_pipeline::{ManagedPipeline, ManagedPipelineDescription};
use oxydoras_vulkan::engine::pipeline::managed_pipeline_layout::{ManagedPipelineLayout, ManagedPipelineLayoutDescription};
use oxydoras_vulkan::engine::vulkan_renderer::VulkanRenderer;
use oxydoras_vulkan::errors::vk_error::VkError;
use oxydoras_vulkan::engine::image::image_view_resource_trait::ImageViewResourceTrait;
use oxydoras_vulkan::engine::image::rendering_attachment_image::RenderingAttachmentImage;
use oxydoras_vulkan::wrappers::descriptor_set_layout::DescriptorSetLayout;

pub const VULKAN_LIB_NAME: &str = "./thirdparty/VulkanRT-X64-1.4.357.0-Components/x64/vulkan-1.dll";
pub const SHADER_VERTEX: &str = "./oxydoras-example/resources/010_sponza/shader.vert.spv";
pub const SHADER_FRAGMENT: &str = "./oxydoras-example/resources/010_sponza/shader.frag.spv";

fn main() {
    if let Err(err) = run() {
        eprintln!("{:#?}", err);
    }
}

fn run() -> Result<(), CoreError> {

    let file_appender = tracing_appender::rolling::never("logs", "engine-example-010.log",);
    let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender); //std::io::stdout()
    tracing_subscriber::registry()
        .with(fmt::Layer::default().with_writer(non_blocking))
        .with(filter::Targets::new()
            .with_target("oxydoras_vulkan", Level::TRACE)
            .with_target("oxydoras_core", Level::TRACE)
        )
        .init();

    Application::new(
        Path::new("oxydoras-example/resources/config-10-sponza.toml"),
        Box::new(ExampleGameState::new()),
        Box::new(ExampleRenderer::new())
    )?.run()

}

pub struct ExampleGameState {
    pub scene: Scene,
    pub camera_controller: FpsCameraController,
}

impl ExampleGameState {
    pub fn new() -> ExampleGameState {
        Self {
            scene: Scene::new(SceneDescription::default(800.0, 600.0)).expect("Failed to create scene"),
            camera_controller: FpsCameraController,
        }
    }
}

impl GameState for ExampleGameState {

    fn on_enter(&mut self, engine: &mut EngineContext) -> Result<(), CoreError> {

        self.scene = Scene::load_from_file(
            "oxydoras-example/resources/010_sponza/scene.toml",
            SceneDescription::default(800.0, 600.0),
            &mut engine.asset_service,
        )?;

        Ok(())

    }

    fn on_exit(&mut self, _engine: &mut EngineContext) -> Result<(), CoreError> {
        Ok(())
    }

    fn input(&mut self, engine: &mut EngineContext, frame: &mut FrameContext) -> Result<(), CoreError> {

        engine.asset_service.update();
        self.scene.update();

        self.camera_controller.on_input(&frame.input, &mut self.scene.camera, &frame.frame_time);

        Ok(())

    }

    fn update(&mut self, _engine: &mut EngineContext, _frame: &mut FrameContext, _dt: Duration) -> Result<(), CoreError> {
        Ok(())
    }

    fn build_views(&mut self, frame: &mut FrameContext) -> Result<(), CoreError> {
        frame.add_scene_view(self.scene.create_view(frame.interpolation_alpha)?);
        Ok(())
    }

    fn execute_commands(&mut self, _engine: &mut EngineContext, _frame: &mut FrameContext) -> Result<(), CoreError> {
        Ok(())
    }

}

#[derive(Debug)]
struct FrameData {
    depth_attachment: RenderingAttachmentImage
}

struct ExampleRenderer {
    renderer_helper: RendererHelper,
    frame_data: RendererResource<FrameInFlightManager<FrameData>>,
    pipeline_layout: RendererResource<ManagedPipelineLayout>,
    pipeline: RendererResource<ManagedPipeline>,
    gpu_resource_manager: RendererResource<GpuResourceManager>,
    descriptor_pool: RendererResource<ManagedDescriptorPool>,
    uniform_globals: RendererResource<FrameUniform<UniformGlobals>>,
}

impl ExampleRenderer {

    pub fn new() -> Self {
        ExampleRenderer {
            renderer_helper: RendererHelper::new(),
            frame_data: RendererResource::new(),
            pipeline_layout: RendererResource::new(),
            pipeline: RendererResource::new(),
            gpu_resource_manager: RendererResource::new(),
            descriptor_pool: RendererResource::new(),
            uniform_globals: RendererResource::new(),
        }
    }

}

impl RendererTrait for ExampleRenderer {

    fn setup(&mut self, vulkan_context: Arc<VulkanContext>, _asset_service: &AssetService) -> Result<(), CoreError> {

        self.renderer_helper.setup(vulkan_context.clone())?;

        let frames = FrameInFlightManager::create(
            vulkan_context.swap_chain().swap_chain_image_count() as _,
            |_| {
                Ok(
                    FrameData {
                        depth_attachment: RenderingAttachmentImage::depth(
                            vulkan_context.vulkan(),
                            vulkan_context.device(),
                            vulkan_context.physical_device(),
                            vulkan_context.swap_chain().extent2d().clone()
                        ).map_err(|err| CoreError::VulkanError(err))?
                    }
                )
            }
        )?;

        let gpu_resource_manager = GpuResourceManager::new(vulkan_context.clone())?; //, asset_service
        let descriptor_pool = ManagedDescriptorPool::new(vulkan_context.clone(), &ManagedDescriptorPoolDescription::default()).map_err(|err| CoreError::VulkanError(err))?;
        let uniform_globals = FrameUniform::new(vulkan_context.clone(), &descriptor_pool)?;

        let pipeline_layout = self.create_pipeline_layout(
            vulkan_context.clone(), &[
                gpu_resource_manager.layout(),
                uniform_globals.layout()
            ]).map_err(|err| CoreError::VulkanError(err))?;

        let pipeline = self.create_pipeline(vulkan_context.clone(), &pipeline_layout).map_err(|err| CoreError::VulkanError(err))?;

        self.frame_data.init(frames);
        self.gpu_resource_manager.init(gpu_resource_manager);
        self.descriptor_pool.init(descriptor_pool);
        self.uniform_globals.init(uniform_globals);
        self.pipeline_layout.init(pipeline_layout);
        self.pipeline.init(pipeline);

        Ok(())

    }

    fn destroy(&mut self, vulkan_context: Arc<VulkanContext>) -> Result<(), CoreError> {

        if let Some(mut u_globals) = self.uniform_globals.take() {
            u_globals.destroy();
        }

        if let Some(descriptor_pool) = self.descriptor_pool.take() {
            descriptor_pool.destroy();
        }

        if let Some(gpu_res_manager) = self.gpu_resource_manager.take() {
            gpu_res_manager.destroy();
        }

        if let Some(p) = self.pipeline.take() {
            p.destroy();
        }

        if let Some(p) = self.pipeline_layout.take() {
            p.destroy();
        }

        if let Some(frames) = self.frame_data.take() {
            for frame in &frames {
                frame.depth_attachment.destroy(vulkan_context.vulkan(), vulkan_context.device());
            }
        }

        self.renderer_helper.destroy(vulkan_context)?;

        Ok(())

    }

    fn resize(&mut self, vulkan_context: Arc<VulkanContext>, _new_extent: &VkExtent2D) -> Result<(), CoreError> {

        if let Some(frames) = self.frame_data.take() {
            for frame in &frames {
                frame.depth_attachment.destroy(vulkan_context.vulkan(), vulkan_context.device());
            }
        }

        let frames = FrameInFlightManager::create(
            vulkan_context.swap_chain().swap_chain_image_count() as _,
            |_| {
                Ok(
                    FrameData {
                        depth_attachment: RenderingAttachmentImage::depth(
                            vulkan_context.vulkan(),
                            vulkan_context.device(),
                            vulkan_context.physical_device(),
                            vulkan_context.swap_chain().extent2d().clone()
                        ).map_err(|err| CoreError::VulkanError(err))?
                    }
                )
            }
        )?;
        self.frame_data.init(frames);

        Ok(())

    }

    fn render(&mut self, vulkan_context: Arc<VulkanContext>, vk_renderer: &mut VulkanRenderer, asset_service: &AssetService, frame_context: &mut FrameContext) -> Result<(), CoreError> {

        let image_index = self.renderer_helper.wait_and_acquire(vk_renderer);
        let frame_data = self.frame_data.get_mut();
        let swap_chain = vulkan_context.swap_chain();
        let swap_chain_image = swap_chain.image(image_index as _);
        let extent2d = swap_chain.extent2d();
        let command_buffer = self.renderer_helper.command_buffer();
        let pipeline = self.pipeline.get();
        let pipeline_layout = self.pipeline_layout.get();
        let gpu_resource_manager = self.gpu_resource_manager.get_mut();
        let scene_view = &frame_context.scene_views.first().unwrap();
        let uniform_globals = self.uniform_globals.get_mut();
        let globals = &scene_view.world_data;
        let current_frame = frame_data.current();

        gpu_resource_manager.process_upload_queue(asset_service, 5)?;
        uniform_globals.update(globals)?;

        let depth_attachment = VkRenderingAttachmentInfo::depth(current_frame.depth_attachment.image_view().handle());
        let rendering_attachment = VkRenderingAttachmentInfo::color(swap_chain_image.image_view().handle(), [0.0,0.0,0.0,1.0]);

        command_buffer.reset().map_err(CoreError::VulkanError)?;
        command_buffer.begin().map_err(CoreError::VulkanError)?;
        command_buffer.transition_image_layout(&current_frame.depth_attachment, VkImageLayout::VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL);
        command_buffer.transition_image_layout(swap_chain_image, VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL);
        command_buffer.begin_rendering(extent2d, Some(depth_attachment), &[rendering_attachment]);

        command_buffer.bind_graphic_pipeline(&pipeline);

        gpu_resource_manager.bind(command_buffer, pipeline_layout, 0);
        uniform_globals.bind(command_buffer, pipeline_layout, 1);

        command_buffer.set_viewport_and_scissor(extent2d);

        for model_object in &scene_view.models {

            if let Some(cpu_model) = asset_service.model(&model_object.model) {

                for mesh_handle in &cpu_model.meshes {

                    let cpu_mesh = asset_service.mesh(mesh_handle);
                    let material_handle = cpu_mesh.and_then(|m| m.material_handle).unwrap();

                    gpu_resource_manager.request_mesh(mesh_handle.clone());
                    gpu_resource_manager.request_material(material_handle.clone());

                    if let Some(draw) = gpu_resource_manager.draw_resources(asset_service, mesh_handle)  {
                            command_buffer.bind_vertex_buffer(0, 1, &[draw.mesh.vertex_buffer.handle()],&[0]);
                            command_buffer.bind_index_buffer(draw.mesh.index_buffer.handle(), 0, VkIndexType::VK_INDEX_TYPE_UINT32);
                            command_buffer.push_constants(pipeline_layout.pipeline_layout().handle(), VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT | VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT, 0, &[PushConstants {
                                model_matrix: model_object.transform,
                                material_index: draw.material_index,
                            }]);
                            command_buffer.draw_indexed(draw.mesh.index_count, 1, 0, 0, 0);
                        }
                }

            }

        }

        command_buffer.end_rendering();
        command_buffer.transition_image_layout(swap_chain_image, VkImageLayout::VK_IMAGE_LAYOUT_PRESENT_SRC_KHR);
        command_buffer.end().map_err(CoreError::VulkanError)?;

        self.renderer_helper.present_and_next(vk_renderer, image_index)?;

        frame_data.next_frame();
        uniform_globals.next_frame();

        Ok(())

    }

}

impl ExampleRenderer {

    pub fn create_pipeline_layout(&self, vulkan_context: Arc<VulkanContext>, layout: &[&DescriptorSetLayout]) -> Result<ManagedPipelineLayout, VkError>  {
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

    pub fn create_pipeline(&self, vulkan_context: Arc<VulkanContext>, layout: &ManagedPipelineLayout) -> Result<ManagedPipeline, VkError> {
        ManagedPipeline::new(vulkan_context.clone(), layout, &ManagedPipelineDescription {
            extent: vulkan_context.swap_chain().extent2d().clone(),
            shaders: vec![
                (SHADER_VERTEX, VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT),
                (SHADER_FRAGMENT, VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT)
            ],
            color_blend_attachment_states: &[VkPipelineColorBlendAttachmentState::default()],
            rendering_depth_attachment_format: VkFormat::VK_FORMAT_D32_SFLOAT,
            rendering_color_attachment_formats: &[vulkan_context.swap_chain().format()],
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

#[repr(C)]
pub struct PushConstants {
    pub model_matrix: Mat4,
    pub material_index: u32,
}