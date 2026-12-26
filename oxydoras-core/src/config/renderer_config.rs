use serde::{Deserialize, Serialize};
use crate::error::CoreError;

/// Le rendu.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct RendererConfig {
    /// Active les validation layers, fournies par le SDK Vulkan. Par défaut, seulement dans un programme compilé sans `--release` :
    /// un joueur n'a pas le SDK, et la création de l'instance échouerait. Un fichier créé pendant le développement contient donc `true` :
    /// ne pas le livrer avec le jeu.
    pub enable_debugging: bool,

    /// Attend l'écran pour présenter une image. Sinon, le moteur en dessine autant qu'il peut.
    pub enable_vsync: bool,

    /// Le nombre de frames préparées en même temps, de 1 à [`MAX_FRAMES_IN_FLIGHT`](Self::MAX_FRAMES_IN_FLIGHT). Chacune ajoute de
    /// la fluidité, mais aussi de la mémoire et du retard entre une action et son affichage.
    pub frames_in_flight: u32,
}

impl Default for RendererConfig {
    fn default() -> Self {
        Self { enable_debugging: cfg!(debug_assertions), enable_vsync: false, frames_in_flight: 3 }
    }
}

impl RendererConfig {
    pub const MAX_FRAMES_IN_FLIGHT: u32 = 4;

    pub(super) fn validate(&self) -> Result<(), CoreError> {
        if !(1..=Self::MAX_FRAMES_IN_FLIGHT).contains(&self.frames_in_flight) {
            let reason = format!("{} n'est pas entre 1 et {}", self.frames_in_flight, Self::MAX_FRAMES_IN_FLIGHT);
            return Err(CoreError::ConfigInvalidValue { field: "renderer.frames_in_flight", reason });
        }
        Ok(())
    }
}
