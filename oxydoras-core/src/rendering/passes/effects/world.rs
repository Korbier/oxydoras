//! Quelque chose entre la caméra et la scène.

use oxydoras_ext_vulkan::errors::vk_error::VkError;
use crate::rendering::RenderContext;
use crate::rendering::graph::GraphImage;
use crate::rendering::passes::FullScreenPass;
use crate::rendering::passes::effects::elapsed_time;

/// # Quelque chose entre la caméra et la scène.
///
/// À placer après [`tone_mapping`](Self::tone_mapping) : ces effets attendent des couleurs entre 0 et 1.
impl FullScreenPass {
    /// L'image ondule, l'eau mange le rouge, et des reflets bougent.
    pub fn underwater(context: &RenderContext, source: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        Self::with_settings(context, "sous l'eau", include_bytes!("../shaders/underwater.frag.spv"), &[source], target, elapsed_time())
    }

    /// Des gouttes coulent sur une vitre embuée.
    pub fn rain(context: &RenderContext, source: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        Self::with_settings(context, "pluie sur la vitre", include_bytes!("../shaders/rain.frag.spv"), &[source], target, elapsed_time())
    }

    /// Six parts de l'image, qui se reflètent l'une dans l'autre.
    pub fn kaleidoscope(context: &RenderContext, source: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        Self::embedded(context, "kaléidoscope", include_bytes!("../shaders/kaleidoscope.frag.spv"), &[source], target)
    }
}
