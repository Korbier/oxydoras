use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RendererConfig {
    pub enable_debugging: bool,
    pub enable_vsync: bool,
    pub frames_in_flight: u32,
    pub mips_level_limit: u32,
}