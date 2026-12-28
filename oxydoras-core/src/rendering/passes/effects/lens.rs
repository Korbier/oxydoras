//! L'objectif : ce que fait un appareil photo, ou un défaut de sa lentille.

use oxydoras_ext_vulkan::errors::vk_error::VkError;
use crate::rendering::RenderContext;
use crate::rendering::graph::GraphImage;
use crate::rendering::passes::FullScreenPass;
use crate::rendering::passes::effects::elapsed_time;

/// # L'objectif : ce que fait un appareil photo, ou un défaut de sa lentille.
///
/// À placer après [`tone_mapping`](Self::tone_mapping) : ces effets attendent des couleurs entre 0 et 1.
impl FullScreenPass {
    /// Une image plus nette : les petits détails ressortent. À mettre après [`fxaa`](Self::fxaa), qui adoucit un peu.
    pub fn sharpen(context: &RenderContext, source: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        Self::embedded(context, "netteté", include_bytes!("../shaders/sharpen.frag.spv"), &[source], target)
    }

    /// Des coins plus sombres, qui ramènent le regard au milieu.
    pub fn vignette(context: &RenderContext, source: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        Self::embedded(context, "vignette", include_bytes!("../shaders/vignette.frag.spv"), &[source], target)
    }

    /// Des franges de couleur vers les bords, comme avec une lentille bon marché.
    pub fn chromatic_aberration(context: &RenderContext, source: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        Self::embedded(context, "aberration chromatique", include_bytes!("../shaders/chromatic_aberration.frag.spv"), &[source], target)
    }

    /// Un objectif très large : le milieu gonfle, et les lignes droites se courbent.
    pub fn fisheye(context: &RenderContext, source: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        Self::embedded(context, "grand angle", include_bytes!("../shaders/fisheye.frag.spv"), &[source], target)
    }

    /// Une bande nette au milieu, du flou en haut et en bas, et des couleurs vives : la scène a l'air d'une maquette. Surtout vue d'en haut.
    pub fn tilt_shift(context: &RenderContext, source: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        Self::embedded(context, "maquette", include_bytes!("../shaders/tilt_shift.frag.spv"), &[source], target)
    }

    /// Le grain d'une pellicule, qui change 24 fois par seconde.
    pub fn film_grain(context: &RenderContext, source: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        Self::with_settings(context, "grain de pellicule", include_bytes!("../shaders/film_grain.frag.spv"), &[source], target, elapsed_time())
    }

    /// L'image s'étire vers les bords, comme quand on accélère. Pour un flou qui suit vraiment la caméra : [`motion_blur`](Self::motion_blur).
    pub fn radial_blur(context: &RenderContext, source: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        Self::embedded(context, "flou de vitesse", include_bytes!("../shaders/radial_blur.frag.spv"), &[source], target)
    }
}
