use serde::{Deserialize, Serialize};
use crate::error::CoreError;

/// Le rendu.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct RendererConfig {
    /// Active les validation layers, fournies par le SDK Vulkan. Par défaut, seulement dans un programme compilé sans `--release`.
    /// Sans le SDK, le moteur l'écrit dans les journaux et continue sans elles.
    pub enable_debugging: bool,

    /// Attend l'écran pour présenter une image. Sinon, le moteur en dessine autant qu'il peut, même devant un menu : utile pour mesurer,
    /// mais le GPU chauffe pour des images que l'écran ne montre pas.
    pub enable_vsync: bool,

    /// Dessine tous les objets avec une seule commande, si le GPU sait le faire. À désactiver pour comparer, ou pour chercher une erreur :
    /// l'image doit rester la même.
    pub enable_indirect_draw: bool,

    /// Le nombre de frames préparées en même temps, de 1 à [`MAX_FRAMES_IN_FLIGHT`](Self::MAX_FRAMES_IN_FLIGHT). Chacune ajoute de
    /// la fluidité, mais aussi de la mémoire et du retard entre une action et son affichage.
    pub frames_in_flight: u32,

    /// Ce qu'une frame peut envoyer dans la mémoire du GPU, en Mio : meshes et textures. Le reste attend la suivante. Plus grand : un
    /// chargement plus court, mais des images qui peuvent durer plus longtemps pendant qu'il a lieu.
    pub upload_budget: u32,
}

impl Default for RendererConfig {
    fn default() -> Self {
        Self {
            enable_debugging: cfg!(debug_assertions),
            enable_vsync: true,
            enable_indirect_draw: true,
            frames_in_flight: 3,
            upload_budget: 8,
        }
    }
}

impl RendererConfig {
    pub const MAX_FRAMES_IN_FLIGHT: u32 = 4;

    pub(super) fn validate(&self) -> Result<(), CoreError> {
        if !(1..=Self::MAX_FRAMES_IN_FLIGHT).contains(&self.frames_in_flight) {
            let reason = format!("{} n'est pas entre 1 et {}", self.frames_in_flight, Self::MAX_FRAMES_IN_FLIGHT);
            return Err(CoreError::ConfigInvalidValue { field: "renderer.frames_in_flight", reason });
        }
        if self.upload_budget == 0 {
            return Err(CoreError::ConfigInvalidValue { field: "renderer.upload_budget", reason: "0 : rien n'arriverait jamais sur le GPU".to_string() });
        }
        Ok(())
    }
}
