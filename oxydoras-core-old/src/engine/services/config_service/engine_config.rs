use serde::{Deserialize, Serialize};
use crate::engine::services::config_service::renderer_config::RendererConfig;
use crate::engine::services::config_service::window_config::WindowConfig;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineConfig {
    pub window: WindowConfig,
    pub renderer: RendererConfig,
    pub enable_stat_dashboard: bool,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            window: WindowConfig {
                width: 1280,
                height: 720,
                title: "Default\0".to_string(),
                maximized: false,
                resizable: true,
            },
            renderer: RendererConfig {
                frames_in_flight: 3,
                enable_debugging: true,
                enable_vsync: false,
                mips_level_limit: 99,
            },
            enable_stat_dashboard: false
        }
    }
}