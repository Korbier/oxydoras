//! Le dessin : l'image a l'air faite à la main, ou imprimée.

use oxydoras_ext_vulkan::errors::vk_error::VkError;
use crate::rendering::RenderContext;
use crate::rendering::graph::GraphImage;
use crate::rendering::passes::FullScreenPass;

/// # Le dessin : l'image a l'air faite à la main, ou imprimée.
///
/// À placer après [`tone_mapping`](Self::tone_mapping) : ces effets attendent des couleurs entre 0 et 1.
impl FullScreenPass {
    /// Des aplats de couleur vive et un trait noir.
    pub fn comic(context: &RenderContext, source: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        Self::embedded(context, "bande dessinée", include_bytes!("../shaders/comic.frag.spv"), &[source], target)
    }

    /// Un dessin au crayon : plus c'est sombre, plus les traits se croisent.
    pub fn pencil(context: &RenderContext, source: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        Self::embedded(context, "crayon", include_bytes!("../shaders/pencil.frag.spv"), &[source], target)
    }

    /// Les points d'encre d'un vieux journal en couleurs : cyan, magenta, jaune et noir.
    pub fn halftone(context: &RenderContext, source: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        Self::embedded(context, "trame d'imprimerie", include_bytes!("../shaders/halftone.frag.spv"), &[source], target)
    }

    /// De larges touches de couleur, sans petits détails, mais aux bords nets. Un des plus coûteux : 100 lectures par pixel.
    pub fn oil_painting(context: &RenderContext, source: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        Self::embedded(context, "peinture à l'huile", include_bytes!("../shaders/oil_painting.frag.spv"), &[source], target)
    }

    /// Des morceaux de verre coloré, séparés par du plomb.
    pub fn stained_glass(context: &RenderContext, source: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        Self::embedded(context, "vitrail", include_bytes!("../shaders/stained_glass.frag.spv"), &[source], target)
    }

    /// Une plaque de métal gravée, éclairée d'en haut à gauche.
    pub fn emboss(context: &RenderContext, source: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        Self::embedded(context, "relief", include_bytes!("../shaders/emboss.frag.spv"), &[source], target)
    }

    /// Le bord des objets en tubes lumineux, sur du noir.
    pub fn neon(context: &RenderContext, source: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        Self::embedded(context, "néon", include_bytes!("../shaders/neon.frag.spv"), &[source], target)
    }
}
