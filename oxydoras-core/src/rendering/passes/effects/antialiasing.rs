//! Les bords, plus nets ou plus doux.

use oxydoras_ext_vulkan::errors::vk_error::VkError;
use crate::rendering::RenderContext;
use crate::rendering::graph::GraphImage;
use crate::rendering::passes::FullScreenPass;
use crate::error::CoreError;
use crate::rendering::graph::RenderGraph;
use crate::rendering::passes::effects::settings;
use crate::rendering::passes::full_screen::Settings;
use crate::rendering::{HDR_FORMAT, RenderFrame};

/// Les réglages de `gaussian.frag`. `spacing` : entre deux lectures, en fraction de la hauteur de l'image, pour un même flou dans toutes les
/// fenêtres.
fn blur_step(is_horizontal: bool, spacing: f32) -> impl FnMut(&RenderFrame) -> Settings {
    move |frame| {
        let step = if is_horizontal { [spacing / frame.aspect_ratio(), 0.0] } else { [0.0, spacing] };
        settings(step.map(f32::to_bits))
    }
}

/// # Les bords
impl FullScreenPass {
    /// Adoucit les bords en escalier (*FXAA*). À mettre juste après [`tone_mapping`](Self::tone_mapping), avant les autres effets.
    ///
    /// Rapide, mais il ne voit que l'image finie : un fil plus fin qu'un pixel reste en pointillés.
    pub fn fxaa(context: &RenderContext, source: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        Self::embedded(context, "anticrénelage", include_bytes!("../shaders/fxaa.frag.spv"), &[source], target)
    }

    /// Un flou sur toute l'image, par exemple derrière un menu. En trois passes.
    ///
    /// Marche en HDR comme après [`tone_mapping`](Self::tone_mapping).
    pub fn add_blur<S>(context: &RenderContext, graph: &mut RenderGraph<S>, source: GraphImage, target: GraphImage) -> Result<(), CoreError> {
        // Flou de toute façon : la moitié des pixels en largeur et en hauteur suffit.
        let [half, blurred] = ["flou horizontal", "flou"].map(|name| graph.create_reduced_image(name, HDR_FORMAT, 2));
        Self::add_gaussian(context, graph, "flou", 1.0 / 360.0, source, half, blurred)?;
        graph.add_pass(Self::embedded(context, "flou", include_bytes!("../shaders/replace.frag.spv"), &[source, blurred], target)?)
    }

    /// Un flou de Gauss : horizontal vers `between`, puis vertical vers `target`.
    pub(super) fn add_gaussian<S>(context: &RenderContext, graph: &mut RenderGraph<S>, name: &str, spacing: f32, source: GraphImage, between: GraphImage, target: GraphImage) -> Result<(), CoreError> {
        let shader = include_bytes!("../shaders/gaussian.frag.spv");
        graph.add_pass(Self::with_settings(context, name, shader, &[source], between, blur_step(true, spacing))?)?;
        graph.add_pass(Self::with_settings(context, name, shader, &[between], target, blur_step(false, spacing))?)
    }
}
