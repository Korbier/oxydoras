//! Les couleurs : chaque pixel est changé sans regarder ses voisins, ou presque.

use oxydoras_ext_vulkan::errors::vk_error::VkError;
use crate::rendering::RenderContext;
use crate::rendering::graph::GraphImage;
use crate::rendering::passes::FullScreenPass;
use crate::rendering::passes::effects::elapsed_time;

/// # Les couleurs : chaque pixel est changé sans regarder ses voisins, ou presque.
///
/// À placer après [`tone_mapping`](Self::tone_mapping) : ces effets attendent des couleurs entre 0 et 1.
impl FullScreenPass {
    /// Du noir et blanc un peu contrasté.
    pub fn black_and_white(context: &RenderContext, source: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        Self::embedded(context, "noir et blanc", include_bytes!("../shaders/black_and_white.frag.spv"), &[source], target)
    }

    /// Chaque couleur est remplacée par son contraire.
    pub fn negative(context: &RenderContext, source: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        Self::embedded(context, "négatif", include_bytes!("../shaders/negative.frag.spv"), &[source], target)
    }

    /// Des ombres bleutées, des lumières orangées, plus de contraste, et les bandes noires d'un film.
    pub fn cinema(context: &RenderContext, source: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        Self::embedded(context, "cinéma", include_bytes!("../shaders/cinema.frag.spv"), &[source], target)
    }

    /// Des jumelles de nuit : la moindre lumière est amplifiée, en vert, avec du bruit. Fait pour une scène sombre.
    pub fn night_vision(context: &RenderContext, source: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        Self::with_settings(context, "vision nocturne", include_bytes!("../shaders/night_vision.frag.spv"), &[source], target, elapsed_time())
    }

    /// Du violet au blanc, comme une caméra thermique. Le moteur ne connaît pas la chaleur des objets : ce sont les plus clairs et les plus rouges qui
    /// ont l'air chauds.
    pub fn thermal_vision(context: &RenderContext, source: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        Self::embedded(context, "vision thermique", include_bytes!("../shaders/thermal_vision.frag.spv"), &[source], target)
    }
}
