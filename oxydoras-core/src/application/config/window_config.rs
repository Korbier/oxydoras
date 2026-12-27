use serde::{Deserialize, Serialize};
use crate::error::CoreError;

/// La fenêtre, à son ouverture.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct WindowConfig {
    pub title: String,

    /// En pixels, sans la bordure, de 1 à [`MAX_SIZE`](Self::MAX_SIZE).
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
    /// La plus grande image que les GPU de PC savent tous dessiner.
    pub const MAX_SIZE: u32 = 16_384;

    pub(super) fn validate(&self) -> Result<(), CoreError> {
        for (field, value) in [("window.width", self.width), ("window.height", self.height)] {
            if !(1..=Self::MAX_SIZE).contains(&value) {
                return Err(CoreError::ConfigInvalidValue { field, reason: format!("{value} n'est pas entre 1 et {}", Self::MAX_SIZE) });
            }
        }
        Ok(())
    }
}
