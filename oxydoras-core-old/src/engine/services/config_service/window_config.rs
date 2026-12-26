use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowConfig {

    pub width: u32,
    pub height: u32,

    pub title: String,

    pub maximized: bool,
    pub resizable: bool,

}