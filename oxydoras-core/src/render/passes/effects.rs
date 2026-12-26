use oxydoras_vulkan::errors::vk_error::VkError;
use crate::render::RenderContext;
use crate::render::graph::GraphImage;
use crate::render::passes::FullScreenPass;

/// Les effets prêts à l'emploi. Leurs shaders sont inclus dans le programme.
///
/// Chacun lit `source` et écrit `target`. Pour en enchaîner deux, créer une image entre les deux :
///
/// ```no_run
/// use oxydoras_core::error::GameError;
/// use oxydoras_core::render::RenderContext;
/// use oxydoras_core::render::graph::{GraphImage, RenderGraph};
/// use oxydoras_core::render::passes::FullScreenPass;
///
/// fn add_effects(context: &RenderContext, graph: &mut RenderGraph, scene: GraphImage) -> Result<(), GameError> {
///     let drawing = graph.create_image("dessin", scene.format());
///     graph.add_pass(FullScreenPass::outline(context, scene, drawing)?)?;
///     graph.add_pass(FullScreenPass::old_photo(context, drawing, graph.window())?)?;
///     Ok(())
/// }
/// ```
impl FullScreenPass {
    /// Un trait noir autour des objets, comme dans une bande dessinée. Il suit les changements de luminosité : deux objets aussi clairs l'un que
    /// l'autre ne sont pas séparés.
    pub fn outline(context: &RenderContext, source: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        Self::embedded(context, "contours", include_bytes!("shaders/outline.frag.spv"), source, target)
    }

    /// Une vieille photo : des bruns à la place des couleurs, et des coins plus sombres.
    pub fn old_photo(context: &RenderContext, source: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        Self::embedded(context, "vieille photo", include_bytes!("shaders/old_photo.frag.spv"), source, target)
    }
}
