use std::mem::offset_of;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;
use glam::Vec3;
use tracing::{Level};
use tracing_subscriber::{filter, fmt};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use oxydoras_core::application::application::Application;
use oxydoras_core::common::error::CoreError;
use oxydoras_core::engine::engine_context::EngineContext;
use oxydoras_core::engine::services::asset_service::asset_service::AssetService;
use oxydoras_core::engine::services::asset_service::assets::mesh::Vertex;
use oxydoras_core::engine::services::renderer_service::gpu_resource_manager::gpu_resource_manager::GpuResourceManager;
use oxydoras_core::engine::services::renderer_service::renderer_trait::RendererTrait;
use oxydoras_core::frame::frame_context::FrameContext;
use oxydoras_vulkan::engine::vulkan_context::VulkanContext;
use oxydoras_core::engine::services::renderer_service::renderer_resource::RendererResource;
use oxydoras_core::engine::services::renderer_service::uniforms::uniform_globals::UniformGlobals;
use oxydoras_core::game_state::game_state::GameState;
use oxydoras_core::game_state::scene::components::model_component::ModelComponent;
use oxydoras_core::game_state::scene::components::transform_component::TransformComponent;
use oxydoras_core::game_state::scene::scene::{Scene, SceneDescription};
use oxydoras_example::example_renderer_helper::RendererHelper;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkFormat, VkImageLayout, VkIndexType, VkVertexInputRate};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_flags::VkShaderStageFlags;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_pipeline_color_blend_attachment_state::VkPipelineColorBlendAttachmentState;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_pipeline_vertex_input_state_create_info::{VkVertexInputAttributeDescription, VkVertexInputBindingDescription};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::VkExtent2D;
use oxydoras_vulkan::binding::vk_vulkan_1_3::vk_rendering_attachment_info::VkRenderingAttachmentInfo;
use oxydoras_vulkan::engine::descriptor_set::managed_descriptor_pool::{ManagedDescriptorPool, ManagedDescriptorPoolDescription};
use oxydoras_example::frame_uniform::FrameUniform;
use oxydoras_core::engine::services::stat_service::stat_service::StatsService;
use oxydoras_vulkan::engine::pipeline::managed_pipeline::{ManagedPipeline, ManagedPipelineDescription};
use oxydoras_vulkan::engine::pipeline::managed_pipeline_layout::{ManagedPipelineLayout, ManagedPipelineLayoutDescription};
use oxydoras_vulkan::engine::vulkan_renderer::VulkanRenderer;
use oxydoras_vulkan::errors::vk_error::VkError;
use oxydoras_vulkan::engine::image::image_view_resource_trait::ImageViewResourceTrait;
use oxydoras_vulkan::wrappers::descriptor_set_layout::DescriptorSetLayout;

pub const VULKAN_LIB_NAME: &str = "./thirdparty/VulkanRT-X64-1.4.357.0-Components/x64/vulkan-1.dll";
pub const SHADER_VERTEX: &str = "./oxydoras-example/resources/008_vulkan_draw_triangle_mesh_with_globals/shader.vert.spv";
pub const SHADER_FRAGMENT: &str = "./oxydoras-example/resources/008_vulkan_draw_triangle_mesh_with_globals/shader.frag.spv";

fn main() {
    if let Err(err) = run() {
        eprintln!("{:#?}", err);
    }
}

fn run() -> Result<(), CoreError> {

    let file_appender = tracing_appender::rolling::never("logs", "engine-example-008.log",);
    let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);
    tracing_subscriber::registry()
        .with(fmt::Layer::default().with_writer(non_blocking))
        .with(filter::Targets::new()
            .with_target("oxydoras_vulkan", Level::TRACE)
            .with_target("oxydoras_example", Level::TRACE)
        )
        .init();

    Application::new(
        Path::new("oxydoras-example/resources/config-default.toml"),
        Box::new(ExampleGameState::new()),
        Box::new(ExampleRenderer::new())
    )?.run()

}

pub struct ExampleGameState {
    pub scene: Scene
}

impl ExampleGameState {
    pub fn new() -> ExampleGameState {
        Self {
            scene: Scene::new(SceneDescription {
                width: 800.0,
                height: 600.0,
                fov: 45.0,
                near_plane: 0.1,
                far_plane: 100.0
            }).expect("Failed to create scene")
        }
    }
}

impl GameState for ExampleGameState {

    fn on_enter(&mut self, engine: &mut EngineContext) -> Result<(), CoreError> {

        self.scene.camera.set(Vec3::ZERO, Vec3::new(0.0, 0.0, -1.0));

        if let Ok(model) = engine.asset_service.request_model("oxydoras-example/resources/models/triangle", "triangle_world.gltf") {
            self.scene.ecs_world.spawn((
                ModelComponent::new(model),
                TransformComponent::default()
            ));
        }

        Ok(())

    }

    fn on_exit(&mut self, _engine: &mut EngineContext) -> Result<(), CoreError> {
        Ok(())
    }

    fn input(&mut self, engine: &mut EngineContext, _frame: &mut FrameContext) -> Result<(), CoreError> {
        engine.asset_service.update();
        self.scene.update();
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

struct ExampleRenderer {

    renderer_helper: RendererHelper,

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

        let gpu_resource_manager = GpuResourceManager::new(vulkan_context.clone())?;
        self.gpu_resource_manager.init(gpu_resource_manager);

        let descriptor_pool = ManagedDescriptorPool::new(vulkan_context.clone(), &ManagedDescriptorPoolDescription::default()).map_err(|err| CoreError::VulkanError(err))?;
        self.descriptor_pool.init(descriptor_pool);

        let uniform_globals = FrameUniform::new(vulkan_context.clone(), self.descriptor_pool.get())?;
        let pipeline_layout = self.create_pipeline_layout(vulkan_context.clone(), &[uniform_globals.layout()]).map_err(|err| CoreError::VulkanError(err))?;
        let pipeline = self.create_pipeline(vulkan_context.clone(), &pipeline_layout).map_err(|err| CoreError::VulkanError(err))?;

        self.uniform_globals.init(uniform_globals);
        self.pipeline_layout.init(pipeline_layout);
        self.pipeline.init(pipeline);

        Ok(())

    }

    fn destroy(&mut self, vulkan_context: Arc<VulkanContext>) -> Result<(), CoreError> {

        if let Some(u_globals) = self.uniform_globals.get_mut() {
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

        self.renderer_helper.destroy(vulkan_context)?;

        Ok(())

    }

    fn resize(&mut self, vulkan_context: Arc<VulkanContext>, new_extent: &VkExtent2D) -> Result<(), CoreError> {
        let _ = (vulkan_context, new_extent);
        // TODO: recréer le pipeline avec le nouvel extent si nécessaire.
        Ok(())
    }

    fn render(&mut self, vulkan_context: Arc<VulkanContext>, vk_renderer: &mut VulkanRenderer, asset_service: &AssetService, frame_context: &mut FrameContext) -> Result<(), CoreError> {

        let image_index = self.renderer_helper.wait_and_acquire(vk_renderer);

        let swap_chain = vulkan_context.swap_chain();
        let swap_chain_image = swap_chain.image(image_index as _);
        let extent2d = swap_chain.extent2d();
        let command_buffer = self.renderer_helper.command_buffer();
        let pipeline = self.pipeline.get();
        let pipeline_layout = self.pipeline_layout.get();
        let scene_view = &frame_context.scene_views.first().unwrap();
        let u_globals = self.uniform_globals.get_mut();
        let gpu_resource_manager = self.gpu_resource_manager.get_mut();
        let globals = &scene_view.world_data;

        gpu_resource_manager.process_upload_queue(asset_service, 2)?;

        u_globals.update(globals)?;

        let rendering_attachment = VkRenderingAttachmentInfo::color(swap_chain_image.image_view().handle(), [0.0,0.0,0.0,0.0]);

        command_buffer.reset().map_err(CoreError::VulkanError)?;
        command_buffer.begin().map_err(CoreError::VulkanError)?;
        command_buffer.transition_image_layout(swap_chain_image, VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL);
        command_buffer.begin_rendering(extent2d, None, &[rendering_attachment]);

        command_buffer.bind_graphic_pipeline(&pipeline);
        command_buffer.set_viewport_and_scissor(extent2d);

        u_globals.bind(command_buffer, pipeline_layout, 0);

        for model_object in &scene_view.models {

            if let Some(model) = asset_service.model(&model_object.model) {

                for mesh_handle in &model.meshes {

                    gpu_resource_manager.request_mesh(mesh_handle.clone());

                    if let Some(mesh) = gpu_resource_manager.ready_mesh(&mesh_handle) {

                        command_buffer.bind_vertex_buffer(0, 1, &[mesh.vertex_buffer.handle()],&[0]);
                        command_buffer.bind_index_buffer(mesh.index_buffer.handle(), 0, VkIndexType::VK_INDEX_TYPE_UINT32);
                        command_buffer.draw_indexed(mesh.index_count, 1, 0, 0, 0);

                    }

                }

            }

        }

        command_buffer.end_rendering();
        command_buffer.transition_image_layout(swap_chain_image, VkImageLayout::VK_IMAGE_LAYOUT_PRESENT_SRC_KHR);
        command_buffer.end().map_err(CoreError::VulkanError)?;

        self.renderer_helper.present_and_next(vk_renderer, image_index)?;
        u_globals.next_frame();

        Ok(())

    }

}


impl ExampleRenderer {

    pub fn create_pipeline_layout(&self, vulkan_context: Arc<VulkanContext>, layout: &[&DescriptorSetLayout]) -> Result<ManagedPipelineLayout, VkError>  {
        ManagedPipelineLayout::new(vulkan_context.clone(), &ManagedPipelineLayoutDescription {
            set_layouts: layout.iter().map(|l| l.handle()).collect::<Vec<_>>().as_slice(),
            push_constant_ranges: &[]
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
            rendering_color_attachment_formats: &[vulkan_context.swap_chain().format()],
            vertex_input_binding_description: &[
                VkVertexInputBindingDescription {
                    binding: 0,
                    stride: size_of::<Vertex>() as _,
                    input_rate: VkVertexInputRate::VK_VERTEX_INPUT_RATE_VERTEX
                }
            ],
            vertex_input_attribute_description: &[
                VkVertexInputAttributeDescription::new(0, 0, VkFormat::VK_FORMAT_R32G32B32A32_SFLOAT, offset_of!(Vertex, position) as _)
            ],
            ..Default::default()
        })
    }

}

