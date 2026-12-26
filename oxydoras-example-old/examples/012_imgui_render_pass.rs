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
use oxydoras_core::engine::services::renderer_service::render_graph::pass::{PassResource};
use oxydoras_core::engine::services::renderer_service::render_graph::resource_id::{ResourceId, PASS_RESOURCE_DEPTH, PASS_RESOURCE_SWAPCHAIN};
use oxydoras_core::engine::services::renderer_service::render_pass::imgui::debug_gui_builders::GuiBuilders;
use oxydoras_core::engine::services::renderer_service::render_pass::imgui_pass::{ImguiPass};
use oxydoras_example::render_pass::renderer_helper::{RendererHelper, RendererHelperDescription};
use oxydoras_core::engine::services::renderer_service::renderer_trait::RendererTrait;
use oxydoras_example::frame_uniform::FrameUniform;
use oxydoras_core::engine::services::renderer_service::uniforms::uniform_globals::UniformGlobals;
use oxydoras_core::frame::frame_context::{FrameContext, GameStateGuiBuilder};
use oxydoras_vulkan::engine::vulkan_context::VulkanContext;
use oxydoras_vulkan::engine::descriptor_set::managed_descriptor_pool::{ManagedDescriptorPool, ManagedDescriptorPoolDescription};
use oxydoras_core::engine::services::renderer_service::renderer_resource::RendererResource;
use oxydoras_core::engine::services::stat_service::stat_service::StatsService;
use oxydoras_core::game_state::game_state::GameState;
use oxydoras_core::game_state::scene::controller::fps_camera_controller::FpsCameraController;
use oxydoras_core::game_state::scene::scene::{Scene, SceneDescription};
use oxydoras_example::render_pass::simple_geometry_pass::SimpleGeometryPass;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkFormat};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::{VkExtent2D};
use oxydoras_vulkan::engine::vulkan_renderer::VulkanRenderer;

pub const PASS_RESOURCE_ALBEDO: PassResource = PassResource { id: ResourceId("albedo"), format: VkFormat::VK_FORMAT_R16G16B16A16_UNORM, is_depth: false };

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
        Path::new("oxydoras-example/resources/012_imgui_render_pass/config.toml"),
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
            "oxydoras-example/resources/012_imgui_render_pass/scene.toml",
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

    fn create_gui_builder(&self) -> Option<Box<GameStateGuiBuilder>> {
        Some(
            GuiBuilders::stats_window()
        )
    }

    fn execute_commands(&mut self, _engine: &mut EngineContext, _frame: &mut FrameContext) -> Result<(), CoreError> {
        Ok(())
    }
}

// ── ExampleRenderer ───────────────────────────────────────────────────────────

struct ExampleRenderer {
    renderer_helper: RendererResource<RendererHelper>,
    descriptor_pool: RendererResource<ManagedDescriptorPool>,
    resources: RendererResource<Resources>,
}

impl ExampleRenderer {
    pub fn new() -> Self {
        ExampleRenderer {
            renderer_helper: RendererResource::new(),
            descriptor_pool: RendererResource::new(),
            resources: RendererResource::new(),
        }
    }

}

impl RendererTrait for ExampleRenderer {

    fn setup(&mut self, vulkan_context: Arc<VulkanContext>, asset_service: &mut AssetService) -> Result<(), CoreError> {

        let descriptor_pool = ManagedDescriptorPool::new(
            vulkan_context.clone(),
            &ManagedDescriptorPoolDescription::default(),
        ).map_err(CoreError::VulkanError)?;
        let uniform_globals = FrameUniform::<UniformGlobals>::new(vulkan_context.clone(), &descriptor_pool)?;
        let mut resources = Resources::default();
        resources.insert(uniform_globals);

        let mut renderer_helper = RendererHelper::new(vulkan_context.clone(), RendererHelperDescription {
            pass_resources: vec![
                PASS_RESOURCE_DEPTH, PASS_RESOURCE_ALBEDO
            ]
        });

        renderer_helper.compile_render_graph(vec![
            Box::new(SimpleGeometryPass::new(
                vulkan_context.clone(),
                &renderer_helper.gpu_resource_manager(),
                resources.get::<FrameUniform<UniformGlobals>>().expect("UniformGlobals manquant"),
                PASS_RESOURCE_DEPTH,
                PASS_RESOURCE_ALBEDO,
            )?),
            Box::new(ImguiPass::new(vulkan_context.clone(), &renderer_helper.render_graph_registry(), asset_service, renderer_helper.gpu_resource_manager(),  PASS_RESOURCE_ALBEDO, PASS_RESOURCE_SWAPCHAIN)?)
        ]);

        self.descriptor_pool.init(descriptor_pool);
        self.resources.init(resources);
        self.renderer_helper.init(renderer_helper);

        Ok(())

    }

    fn destroy(&mut self, vulkan_context: Arc<VulkanContext>) -> Result<(), CoreError> {
        if let Some(mut renderer_helper) = self.renderer_helper.take() {
            renderer_helper.destroy(vulkan_context)?;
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
        Ok(())
    }

    fn resize(&mut self, vulkan_context: Arc<VulkanContext>, new_extent: &VkExtent2D) -> Result<(), CoreError> {
        self.renderer_helper.get_mut().resize(vulkan_context, new_extent);
        Ok(())
    }

    fn render(&mut self, vulkan_context: Arc<VulkanContext>, vk_renderer: &mut VulkanRenderer, asset_service: &AssetService, frame_context: &mut FrameContext) -> Result<(), CoreError> {

        let renderer_helper = self.renderer_helper.get_mut();
        let resources = self.resources.get_mut();
        let image_index = renderer_helper.wait_and_acquire(vk_renderer);

        if let Some(scene_view) = frame_context.scene_views.first() {
            resources
                .get_mut::<FrameUniform<UniformGlobals>>()
                .ok_or_else(|| CoreError::GenericError("UniformGlobals absent des ressources du renderer".into()))?
                .update(&scene_view.world_data)?;
        }

        renderer_helper.render(vulkan_context.clone(), image_index, asset_service, resources, frame_context)?;
        resources
            .get_mut::<FrameUniform<UniformGlobals>>()
            .ok_or_else(|| CoreError::GenericError("UniformGlobals absent des ressources du renderer".into()))?
            .next_frame();
        renderer_helper.present_and_next(vk_renderer, image_index)?;

        Ok(())

    }

}
