use std::path::Path;
use std::sync::Arc;
use oxydoras_vulkan::errors::vk_error::VkError;
use crate::common::error::CoreError;
use crate::engine::services::asset_service::asset_service::{AssetDescription, AssetService};
use crate::engine::services::config_service::config_service::ConfigService;
use crate::engine::services::config_service::engine_config::EngineConfig;
use crate::engine::services::input_service::{InputDescription, InputService};
use crate::engine::services::renderer_service::renderer_trait::RendererTrait;
use crate::engine::services::renderer_service::renderer_service::{RendererDescription, RendererService};
use crate::engine::services::stat_service::stat_service::StatsService;
use crate::engine::services::window_service::{WindowDescription, WindowService};

/**
* Services moteur
*/
pub struct EngineContext {
    pub config_service: ConfigService,
    pub window_service: WindowService,
    pub input_service: Box<InputService>,
    pub asset_service: AssetService,
    pub renderer_service: RendererService,
    pub stat_service: Arc<StatsService>,
}

impl EngineContext {

    pub fn new<P: AsRef<Path>>(path: P, renderer: Box<dyn RendererTrait>) -> Result<Self, CoreError> {

        let config_service = ConfigService::load_or_create_default(path.as_ref())?;
        let stat_service = StatsService::new();

        let window_description = EngineContext::create_window_description(&config_service.config)?;
        let input_description = EngineContext::create_input_description(&config_service.config)?;
        let asset_description = EngineContext::create_asset_description(&config_service.config)?;
        let renderer_description = EngineContext::create_renderer_description(&config_service.config)?;

        let window_service = WindowService::new(&window_description, stat_service.clone())?;
        let input_service = InputService::new(&window_service, &input_description, stat_service.clone());
        let asset_service = AssetService::new(&asset_description);

        let renderer_service = RendererService::new(
            &renderer_description,
            |instance| window_service.create_vk_surface(&instance).map_err(|_| VkError::SurfaceCreationError),
            renderer,
            stat_service.clone()
        )?;

        Ok(EngineContext {
            config_service,
            window_service,
            input_service,
            asset_service,
            renderer_service,
            stat_service,
        })

    }

    pub fn setup(&mut self) -> Result<(), CoreError> {
        self.renderer_service.setup(&mut self.asset_service, )
    }

    pub fn destroy(&mut self) -> Result<(), CoreError> {
        self.renderer_service.destroy()
    }

}

impl EngineContext {

    fn create_window_description(engine_config: &EngineConfig) -> Result<WindowDescription, CoreError> {

        let window_config = &engine_config.window;

        Ok(WindowDescription {
            window_resizable: window_config.resizable,
            window_maximized: window_config.maximized,
            window_title: window_config.title.clone(),
            window_width: window_config.width,
            window_height: window_config.height,
        })

    }

    fn create_input_description(_engine_config: &EngineConfig) -> Result<InputDescription, CoreError> {
        Ok(InputDescription {})
    }

    fn create_asset_description(engine_config: &EngineConfig) -> Result<AssetDescription, CoreError> {
        Ok(AssetDescription {
            mip_level_limit: engine_config.renderer.mips_level_limit,
        })
    }

    fn create_renderer_description(engine_config: &EngineConfig) -> Result<RendererDescription, CoreError> {

        let window_config = &engine_config.window;
        let renderer_config = &engine_config.renderer;

        Ok(RendererDescription {
            width: window_config.width,
            height: window_config.height,
            frames_in_flight: renderer_config.frames_in_flight,
            enable_debugging: renderer_config.enable_debugging,
            enable_vsync: renderer_config.enable_vsync,
        })

    }


}

