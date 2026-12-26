use serde::{Deserialize, Serialize};
use crate::error::CoreError;

/// La fenêtre, à son ouverture.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct WindowConfig {
    pub title: String,

    /// En pixels, sans la bordure.
    pub width: u32,
    pub height: u32,

    pub maximized: bool,
    pub resizable: bool,
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self { title: "Oxydoras".to_string(), width: 1280, height: 720, maximized: false, resizable: true }
    }
}

impl WindowConfig {
    pub(super) fn validate(&self) -> Result<(), CoreError> {
        for (field, value) in [("window.width", self.width), ("window.height", self.height)] {
            if value == 0 {
                return Err(CoreError::ConfigInvalidValue { field, reason: "doit valoir au moins 1".to_string() });
            }
        }
        Ok(())
    }
}
