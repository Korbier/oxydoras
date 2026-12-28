//! Les effets prêts à l'emploi, rangés par genre.

mod antialiasing;
mod color;
mod drawing;
mod lens;
mod light;
mod screen;
mod world;

use oxydoras_ext_vulkan::errors::vk_error::VkError;
use crate::rendering::graph::GraphImage;
use crate::rendering::passes::FullScreenPass;
use crate::rendering::passes::full_screen::Settings;
use crate::rendering::{RenderContext, RenderFrame};

/// Complète avec des zéros, que le shader ne lit pas.
fn settings<const N: usize>(values: [u32; N]) -> Settings {
    const { assert!(N <= size_of::<Settings>() / 4) };
    let mut settings = Settings::default();
    settings[..N].copy_from_slice(&values);
    settings
}

/// Pour un effet animé, qui ne reçoit que le temps, en secondes. Il s'arrête quand l'effet est coupé.
fn elapsed_time() -> impl FnMut(&RenderFrame) -> Settings {
    let mut time = 0.0_f32;
    move |frame| {
        // Repart de zéro toutes les heures : un `f32` trop grand n'aurait plus assez de précision, et l'animation saccaderait.
        time = (time + frame.view.frame.elapsed.as_secs_f32()) % 3600.0;
        settings([time.to_bits()])
    }
}

/// Les effets prêts à l'emploi. Leurs shaders sont inclus dans le programme. `doc/oxydoras-core/09-effets.md` les montre en images et explique
/// comment ils marchent.
///
/// Chacun lit `source` et écrit `target`. Certains lisent aussi `depth`, la profondeur de la scène : une image créée avec
/// [`RenderContext::depth_format`], car celle du moteur ne se lit pas. Ceux qui demandent plusieurs passes, comme [`add_bloom`](Self::add_bloom),
/// les ajoutent eux-mêmes au graphe, sous un seul nom : les couper se fait donc d'un coup.
///
/// Pour en enchaîner deux, créer une image entre les deux :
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
        let shader = include_bytes!("../shaders/tone_mapping.frag.spv");
        Self::with_settings(context, "tone mapping", shader, &[source], target, |frame| {
            // Dans l'ordre de `ToneMapping`, dans `tone_mapping.frag`.
            let tone_mapping = &frame.view.tone_mapping;
            settings([tone_mapping.light_factor().to_bits(), tone_mapping.curve as u32])
        })
    }

    /// Recopie l'image telle quelle, pour remplacer une passe coupée.
    pub(crate) fn copy(context: &RenderContext, source: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        Self::embedded(context, "copie", include_bytes!("../shaders/copy.frag.spv"), &[source], target)
    }

    /// Un trait noir autour des objets, comme dans une bande dessinée. Il suit les changements de luminosité : deux objets aussi clairs l'un que
    /// l'autre ne sont pas séparés.
    pub fn outline(context: &RenderContext, source: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        Self::embedded(context, "contours", include_bytes!("../shaders/outline.frag.spv"), &[source], target)
    }

    /// Une vieille photo : des bruns à la place des couleurs, et des coins plus sombres.
    pub fn old_photo(context: &RenderContext, source: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        Self::embedded(context, "vieille photo", include_bytes!("../shaders/old_photo.frag.spv"), &[source], target)
    }
}
