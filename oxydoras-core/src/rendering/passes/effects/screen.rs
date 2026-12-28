//! Les écrans, bons ou mauvais.

use oxydoras_ext_vulkan::errors::vk_error::VkError;
use crate::rendering::RenderContext;
use crate::rendering::graph::GraphImage;
use crate::rendering::passes::FullScreenPass;
use crate::rendering::passes::effects::elapsed_time;

/// # Les écrans, bons ou mauvais.
///
/// À placer après [`tone_mapping`](Self::tone_mapping) : ces effets attendent des couleurs entre 0 et 1.
impl FullScreenPass {
    /// Un vieil écran cathodique : l'image se bombe, avec des lignes horizontales, des bords sombres, et le rouge et le bleu un peu décalés.
    ///
    /// À mettre en dernier, juste avant l'interface. Après [`pixel_art`](Self::pixel_art), chaque rangée de gros pixels a sa ligne.
    pub fn crt(context: &RenderContext, source: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        Self::embedded(context, "écran cathodique", include_bytes!("../shaders/crt.frag.spv"), &[source], target)
    }

    /// Une vieille console : de gros pixels, 512 couleurs, et une trame de points pour imiter celles d'entre deux.
    pub fn pixel_art(context: &RenderContext, source: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        Self::embedded(context, "pixel art", include_bytes!("../shaders/pixel_art.frag.spv"), &[source], target)
    }

    /// La console de poche de 1989 : 144 pixels de haut et quatre verts.
    pub fn game_boy(context: &RenderContext, source: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        Self::embedded(context, "console de poche", include_bytes!("../shaders/game_boy.frag.spv"), &[source], target)
    }

    /// Deux couleurs en tout, et une trame de points pour imiter les autres, comme sur les premiers ordinateurs à souris.
    pub fn one_bit(context: &RenderContext, source: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        Self::embedded(context, "un bit", include_bytes!("../shaders/one_bit.frag.spv"), &[source], target)
    }

    /// L'image écrite avec des signes, dans une vieille console.
    pub fn ascii(context: &RenderContext, source: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        Self::embedded(context, "texte", include_bytes!("../shaders/ascii.frag.spv"), &[source], target)
    }

    /// Un écran géant vu de trop près : des lampes rondes, une par case.
    pub fn led_wall(context: &RenderContext, source: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        Self::embedded(context, "mur de lampes", include_bytes!("../shaders/led_wall.frag.spv"), &[source], target)
    }

    /// Une vidéo mal reçue : des bandes glissent, des blocs se trompent de place, les couleurs se décollent. Par moments.
    pub fn glitch(context: &RenderContext, source: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        Self::with_settings(context, "panne", include_bytes!("../shaders/glitch.frag.spv"), &[source], target, elapsed_time())
    }

    /// Une cassette usée : des couleurs qui bavent, du bruit, et une bande abîmée qui traverse l'image.
    pub fn vhs(context: &RenderContext, source: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        Self::with_settings(context, "cassette vidéo", include_bytes!("../shaders/vhs.frag.spv"), &[source], target, elapsed_time())
    }
}
