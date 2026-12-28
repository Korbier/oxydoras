use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::pipeline::PipelineDescription;
use crate::rendering::RenderContext;
use crate::rendering::graph::GraphImage;
use crate::rendering::passes::FullScreenPass;
use crate::rendering::passes::full_screen::{FRAGMENT, Settings, VERTEX, VERTEX_SHADER};
use crate::scene::SceneView;

/// Dans l'ordre de `ToneMapping`, dans `tone_mapping.frag`.
fn tone_settings(view: &SceneView) -> Settings {
    [view.tone_mapping.light_factor().to_bits(), view.tone_mapping.curve as u32]
}

/// Les effets prêts à l'emploi. Leurs shaders sont inclus dans le programme. `doc/oxydoras-core/09-effets.md` les montre en images et explique
/// comment ils marchent.
///
/// Chacun lit `source` et écrit `target`. Pour en enchaîner deux, créer une image entre les deux :
///
/// ```no_run
/// use oxydoras_core::error::GameError;
/// use oxydoras_core::rendering::RenderContext;
/// use oxydoras_core::rendering::graph::{GraphImage, RenderGraph};
/// use oxydoras_core::rendering::passes::FullScreenPass;
///
/// fn add_effects(context: &RenderContext, graph: &mut RenderGraph, scene: GraphImage) -> Result<(), GameError> {
///     let drawing = graph.create_image("dessin", scene.format());
///     graph.add_pass(FullScreenPass::outline(context, scene, drawing)?)?;
///     graph.add_pass(FullScreenPass::old_photo(context, drawing, graph.window())?)?;
///     Ok(())
/// }
/// ```
impl FullScreenPass {
    /// Affiche une scène en HDR : la lumière, qui peut dépasser 1, revient entre 0 et 1. Le jeu choisit la courbe et l'exposition dans
    /// [`SceneView::tone_mapping`](crate::scene::SceneView::tone_mapping).
    ///
    /// `source` a le format [`HDR_FORMAT`](crate::rendering::HDR_FORMAT). Se place après la scène, et avant ce qui dessine déjà avec les couleurs de
    /// l'écran, comme une interface :
    ///
    /// ```no_run
    /// use oxydoras_core::error::GameError;
    /// use oxydoras_core::rendering::graph::{GraphImage, RenderGraph};
    /// use oxydoras_core::rendering::passes::FullScreenPass;
    /// use oxydoras_core::rendering::{HDR_FORMAT, RenderContext};
    ///
    /// fn build(context: &RenderContext, graph: &mut RenderGraph) -> Result<(), GameError> {
    ///     let scene = graph.create_image("scène", HDR_FORMAT);
    ///     // ... ici, la passe du jeu qui dessine dans `scene`
    ///     graph.add_pass(FullScreenPass::tone_mapping(context, scene, graph.window())?)?;
    ///     Ok(())
    /// }
    /// ```
    pub fn tone_mapping(context: &RenderContext, source: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        let shaders = PipelineDescription {
            embedded_shaders: &[(VERTEX_SHADER, VERTEX), (include_bytes!("shaders/tone_mapping.frag.spv"), FRAGMENT)],
            ..Default::default()
        };
        Self::with_shaders(context, "tone mapping".to_string(), &shaders, Some(tone_settings), source, target)
    }

    /// Recopie l'image telle quelle, pour remplacer une passe coupée.
    pub(crate) fn copy(context: &RenderContext, source: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        Self::embedded(context, "copie", include_bytes!("shaders/copy.frag.spv"), source, target)
    }

    /// Un trait noir autour des objets, comme dans une bande dessinée. Il suit les changements de luminosité : deux objets aussi clairs l'un que
    /// l'autre ne sont pas séparés.
    pub fn outline(context: &RenderContext, source: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        Self::embedded(context, "contours", include_bytes!("shaders/outline.frag.spv"), source, target)
    }

    /// Une vieille photo : des bruns à la place des couleurs, et des coins plus sombres.
    pub fn old_photo(context: &RenderContext, source: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        Self::embedded(context, "vieille photo", include_bytes!("shaders/old_photo.frag.spv"), source, target)
    }

    /// Un vieil écran cathodique : l'image se bombe, avec des lignes horizontales, des bords sombres, et le rouge et le bleu un peu décalés.
    ///
    /// À mettre en dernier, juste avant l'interface. Après [`pixel_art`](Self::pixel_art), chaque rangée de gros pixels a sa ligne.
    pub fn crt(context: &RenderContext, source: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        Self::embedded(context, "écran cathodique", include_bytes!("shaders/crt.frag.spv"), source, target)
    }

    /// Une vieille console : de gros pixels, 512 couleurs, et une trame de points pour imiter celles d'entre deux.
    pub fn pixel_art(context: &RenderContext, source: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        Self::embedded(context, "pixel art", include_bytes!("shaders/pixel_art.frag.spv"), source, target)
    }
}
