use std::path::Path;
use std::sync::Arc;
use std::time::Duration;
use tracing::{Level};
use tracing_subscriber::{filter, fmt};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use oxydoras_core::application::application::Application;
use oxydoras_core::common::error::CoreError;
use oxydoras_core::common::resources::Resources;
use oxydoras_core::engine::engine_context::EngineContext;
use oxydoras_core::engine::services::asset_service::asset_service::AssetService;
use oxydoras_core::engine::services::renderer_service::gpu_resource_manager::gpu_resource_manager::GpuResourceManager;
use oxydoras_core::engine::services::renderer_service::render_graph::graph::{CompiledRenderGraph, RenderGraphBuilder};
use oxydoras_core::engine::services::renderer_service::render_graph::pass::{PassContext};
use oxydoras_core::engine::services::renderer_service::render_graph::render_graph_registry::{RenderGraphRegistry, TransientDescription};
use oxydoras_core::engine::services::renderer_service::render_graph::resource_id::{PASS_RESOURCE_DEPTH, PASS_RESOURCE_SWAPCHAIN};
use oxydoras_core::engine::services::renderer_service::renderer_trait::RendererTrait;
use oxydoras_example::frame_uniform::FrameUniform;
use oxydoras_core::engine::services::renderer_service::uniforms::uniform_globals::UniformGlobals;
use oxydoras_core::frame::frame_context::FrameContext;
use oxydoras_vulkan::engine::vulkan_context::VulkanContext;
use oxydoras_core::engine::services::renderer_service::renderer_resource::RendererResource;
use oxydoras_example::example_renderer_helper::RendererHelper;
use oxydoras_core::engine::services::stat_service::stat_service::StatsService;
use oxydoras_core::game_state::game_state::GameState;
use oxydoras_core::game_state::scene::controller::fps_camera_controller::FpsCameraController;
use oxydoras_core::game_state::scene::scene::{Scene, SceneDescription};
use oxydoras_example::render_pass::simple_geometry_pass::SimpleGeometryPass;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::{VkExtent2D};
use oxydoras_vulkan::engine::descriptor_set::managed_descriptor_pool::{ManagedDescriptorPool, ManagedDescriptorPoolDescription};
use oxydoras_vulkan::engine::vulkan_renderer::VulkanRenderer;

pub const VULKAN_LIB_NAME: &str = "./thirdparty/VulkanRT-X64-1.4.357.0-Components/x64/vulkan-1.dll";

fn main() {
    if let Err(err) = run() {
        eprintln!("{:#?}", err);
    }
}

fn run() -> Result<(), CoreError> {

    //let file_appender = tracing_appender::rolling::never("logs", "engine-example-011.log",);
    let (non_blocking, _guard) = tracing_appender::non_blocking(std::io::stdout()); //std::io::stdout()
    tracing_subscriber::registry()
        .with(fmt::Layer::default().with_writer(non_blocking))
        .with(filter::Targets::new()
            .with_target("oxydoras_vulkan", Level::TRACE)
            .with_target("oxydoras_core", Level::TRACE)
        )
        .init();

    Application::new(
        Path::new("oxydoras-example/resources/config-default.toml"),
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
            "oxydoras-example/resources/011_render_graph/scene.toml",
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

// ── ExampleRenderer ───────────────────────────────────────────────────────────

struct ExampleRenderer {
    renderer_helper: RendererHelper,
    render_graph_registry: RendererResource<RenderGraphRegistry>,
    graph: RendererResource<CompiledRenderGraph>,
    gpu_resource_manager: RendererResource<GpuResourceManager>,
    descriptor_pool: RendererResource<ManagedDescriptorPool>,
    resources: RendererResource<Resources>,
}

impl ExampleRenderer {
    pub fn new() -> Self {
        ExampleRenderer {
            render_graph_registry: RendererResource::new(),
            renderer_helper: RendererHelper::new(),
            graph: RendererResource::new(),
            gpu_resource_manager: RendererResource::new(),
            descriptor_pool: RendererResource::new(),
            resources: RendererResource::new(),
        }
    }
}

impl RendererTrait for ExampleRenderer {

    fn setup(&mut self, vulkan_context: Arc<VulkanContext>, _asset_service: &AssetService) -> Result<(), CoreError> {

        self.renderer_helper.setup(vulkan_context.clone())?;

        let mut registry = RenderGraphRegistry::new(vulkan_context.swap_chain().swap_chain_image_count() as _);
        registry.declare_transient(vulkan_context.clone(), PASS_RESOURCE_DEPTH, TransientDescription::from_pass_resource(PASS_RESOURCE_DEPTH));
        self.render_graph_registry.init(registry);

        let gpu_resource_manager = GpuResourceManager::new(vulkan_context.clone())?;
        let descriptor_pool = ManagedDescriptorPool::new(vulkan_context.clone(), &ManagedDescriptorPoolDescription::default()).map_err(CoreError::VulkanError)?;
        let uniform_globals = FrameUniform::<UniformGlobals>::new(vulkan_context.clone(), &descriptor_pool)?;
        let mut resources = Resources::default();
        resources.insert(uniform_globals);

        let geometry_pass = SimpleGeometryPass::new(
            vulkan_context.clone(),
            &gpu_resource_manager,
            resources.get::<FrameUniform<UniformGlobals>>().expect("UniformGlobals manquant"),
            PASS_RESOURCE_DEPTH,
            PASS_RESOURCE_SWAPCHAIN,
        )?;

        let mut builder = RenderGraphBuilder::new();
        builder.add_pass(Box::new(geometry_pass));
        self.graph.init(builder.compile());

        self.gpu_resource_manager.init(gpu_resource_manager);
        self.descriptor_pool.init(descriptor_pool);
        self.resources.init(resources);

        Ok(())

    }

    fn destroy(&mut self, vulkan_context: Arc<VulkanContext>) -> Result<(), CoreError> {

        if let Some(mut graph) = self.graph.take() {
            graph.destroy_all(vulkan_context.clone());
        }

        if let Some(mut render_graph_registry) = self.render_graph_registry.take() {
            render_graph_registry.destroy_all(vulkan_context.clone());
        }

        if let Some(mut resources) = self.resources.take() {
            resources
                .get_mut::<FrameUniform<UniformGlobals>>()
                .expect("UniformGlobals manquant")
                .destroy();
        }

        if let Some(descriptor_pool) = self.descriptor_pool.take() {
            descriptor_pool.destroy();
        }

        if let Some(gpu_res_manager) = self.gpu_resource_manager.take() {
            gpu_res_manager.destroy();
        }

        self.renderer_helper.destroy(vulkan_context)?;

        Ok(())

    }

    fn resize(&mut self, vulkan_context: Arc<VulkanContext>, new_extent: &VkExtent2D) -> Result<(), CoreError> {
        self.render_graph_registry.get_mut().recreate_all(vulkan_context.clone());
        self.graph.get_mut().resize_all(vulkan_context, self.render_graph_registry.get(), new_extent)?;
        Ok(())
    }

    fn render(&mut self, vulkan_context: Arc<VulkanContext>, vk_renderer: &mut VulkanRenderer, asset_service: &AssetService, frame_context: &mut FrameContext) -> Result<(), CoreError> {

        let image_index = self.renderer_helper.wait_and_acquire(vk_renderer);
        let frame_in_flight_index = self.renderer_helper.current_frame();

        let command_buffer = self.renderer_helper.command_buffer();
        let registry = self.render_graph_registry.get();
        let graph = self.graph.get_mut();
        let gpu_resource_manager = self.gpu_resource_manager.get_mut();
        let resources = self.resources.get_mut();

        gpu_resource_manager.process_upload_queue(asset_service, 5)?;

        if let Some(scene_view) = frame_context.scene_views.first() {
            resources
                .get_mut::<FrameUniform<UniformGlobals>>()
                .ok_or_else(|| CoreError::GenericError("UniformGlobals absent des ressources du renderer".into()))?
                .update(&scene_view.world_data)?;
        }

        command_buffer.reset().map_err(CoreError::VulkanError)?;
        command_buffer.begin().map_err(CoreError::VulkanError)?;
        graph.execute(registry, &mut PassContext {
            vk_context: vulkan_context,
            render_graph_registry: registry,
            command_buffer,
            gpu_resource_manager,
            asset_service,
            renderer_resource: resources,
            frame_context,
            frame_index: frame_in_flight_index,
            image_index: image_index as usize,
        })?;
        command_buffer.end().map_err(CoreError::VulkanError)?;

        self.renderer_helper.present_and_next(vk_renderer, image_index)?;

        resources
            .get_mut::<FrameUniform<UniformGlobals>>()
            .ok_or_else(|| CoreError::GenericError("UniformGlobals absent des ressources du renderer".into()))?
            .next_frame();

        Ok(())

    }

}
