//! Tous les effets du moteur, dans l'ordre où ils s'appliquent. Pour t'en servir dans ton jeu, recopie la ligne qui te plaît.

use oxydoras_core::error::{CoreError, GameError};
use oxydoras_core::glam::Vec3;
use oxydoras_core::rendering::graph::{GraphImage, RenderGraph};
use oxydoras_core::rendering::passes::FullScreenPass;
use oxydoras_core::rendering::{GpuMaterials, GpuMeshes, GpuTextures, RenderContext};
use oxydoras_ext_vulkan::errors::vk_error::VkError;

/// Ce que les passes se partagent. Seule `ScenePass` s'en sert.
pub struct Resources {
    pub meshes: GpuMeshes,
    pub textures: GpuTextures,
    pub materials: GpuMaterials,
}

/// Les trois façons d'ajouter un effet, selon ce qu'il lui faut.
#[derive(Clone, Copy)]
#[allow(clippy::type_complexity)] // plus simple à lire en entier
pub enum Effect {
    /// Lit une image, et en écrit une autre.
    Image(fn(&RenderContext, GraphImage, GraphImage) -> Result<FullScreenPass, VkError>),
    /// Lit aussi la profondeur de la scène, pour connaître les distances.
    Depth(fn(&RenderContext, GraphImage, GraphImage, GraphImage) -> Result<FullScreenPass, VkError>),
    /// Ajoute lui-même plusieurs passes au graphe. Reçoit l'image à lire, la profondeur, et l'image à écrire.
    Passes(fn(&RenderContext, &mut RenderGraph<Resources>, GraphImage, GraphImage, GraphImage) -> Result<(), CoreError>),
}

impl Effect {
    pub fn add(self, context: &RenderContext, graph: &mut RenderGraph<Resources>, source: GraphImage, depth: GraphImage, target: GraphImage) -> Result<(), GameError> {
        match self {
            Effect::Image(create) => graph.add_pass(create(context, source, target)?)?,
            Effect::Depth(create) => graph.add_pass(create(context, source, depth, target)?)?,
            Effect::Passes(add) => add(context, graph, source, depth, target)?,
        }
        Ok(())
    }
}

/// Un titre, puis des effets. Chacun a le nom de sa passe, celui à donner à `SceneView::disabled_passes`.
pub type Group = (&'static str, &'static [(&'static str, Effect)]);

/// La couleur du ciel, et du brouillard qui le rejoint.
pub const SKY: Vec3 = Vec3::new(0.2, 0.13, 0.2);

/// Avant le tone mapping : la lumière peut encore dépasser 1.
pub const LIGHT_EFFECTS: Group = (
    "Lumière et distance",
    &[
        ("occlusion ambiante", Effect::Passes(FullScreenPass::add_ambient_occlusion)),
        ("contours des objets", Effect::Depth(FullScreenPass::object_outline)),
        ("brouillard", Effect::Depth(|context, source, depth, target| FullScreenPass::fog(context, source, depth, target, SKY, 30.0))),
        ("profondeur de champ", Effect::Depth(FullScreenPass::depth_of_field)),
        ("flou de mouvement", Effect::Depth(FullScreenPass::motion_blur)),
        ("rayons de lumière", Effect::Passes(|context, graph, source, _, target| FullScreenPass::add_light_rays(context, graph, source, target))),
        ("bloom", Effect::Passes(|context, graph, source, _, target| FullScreenPass::add_bloom(context, graph, source, target))),
        ("reflets d'objectif", Effect::Passes(|context, graph, source, _, target| FullScreenPass::add_lens_flare(context, graph, source, target))),
    ],
);

/// Après le tone mapping : des couleurs entre 0 et 1. Les écrans viennent en dernier, car ils montrent une image déjà finie.
pub const IMAGE_EFFECTS: [Group; 5] = [
    (
        "Objectif",
        &[
            ("anticrénelage", Effect::Image(FullScreenPass::fxaa)),
            ("netteté", Effect::Image(FullScreenPass::sharpen)),
            ("flou", Effect::Passes(|context, graph, source, _, target| FullScreenPass::add_blur(context, graph, source, target))),
            ("flou de vitesse", Effect::Image(FullScreenPass::radial_blur)),
            ("maquette", Effect::Image(FullScreenPass::tilt_shift)),
            ("grand angle", Effect::Image(FullScreenPass::fisheye)),
            ("aberration chromatique", Effect::Image(FullScreenPass::chromatic_aberration)),
            ("vignette", Effect::Image(FullScreenPass::vignette)),
            ("grain de pellicule", Effect::Image(FullScreenPass::film_grain)),
        ],
    ),
    ("Entre la caméra et la scène", &[("sous l'eau", Effect::Image(FullScreenPass::underwater)), ("pluie sur la vitre", Effect::Image(FullScreenPass::rain)), ("kaléidoscope", Effect::Image(FullScreenPass::kaleidoscope))]),
    (
        "Dessin",
        &[
            ("contours", Effect::Image(FullScreenPass::outline)),
            ("bande dessinée", Effect::Image(FullScreenPass::comic)),
            ("peinture à l'huile", Effect::Image(FullScreenPass::oil_painting)),
            ("vitrail", Effect::Image(FullScreenPass::stained_glass)),
            ("crayon", Effect::Image(FullScreenPass::pencil)),
            ("trame d'imprimerie", Effect::Image(FullScreenPass::halftone)),
            ("relief", Effect::Image(FullScreenPass::emboss)),
            ("néon", Effect::Image(FullScreenPass::neon)),
        ],
    ),
    (
        "Couleurs",
        &[
            ("cinéma", Effect::Image(FullScreenPass::cinema)),
            ("noir et blanc", Effect::Image(FullScreenPass::black_and_white)),
            ("vieille photo", Effect::Image(FullScreenPass::old_photo)),
            ("négatif", Effect::Image(FullScreenPass::negative)),
            ("vision nocturne", Effect::Image(FullScreenPass::night_vision)),
            ("vision thermique", Effect::Image(FullScreenPass::thermal_vision)),
        ],
    ),
    (
        "Écrans",
        &[
            ("pixel art", Effect::Image(FullScreenPass::pixel_art)),
            ("console de poche", Effect::Image(FullScreenPass::game_boy)),
            ("un bit", Effect::Image(FullScreenPass::one_bit)),
            ("texte", Effect::Image(FullScreenPass::ascii)),
            ("mur de lampes", Effect::Image(FullScreenPass::led_wall)),
            ("panne", Effect::Image(FullScreenPass::glitch)),
            ("cassette vidéo", Effect::Image(FullScreenPass::vhs)),
            ("écran cathodique", Effect::Image(FullScreenPass::crt)),
        ],
    ),
];

/// Tous les groupes, dans l'ordre.
pub fn groups() -> impl Iterator<Item = &'static Group> {
    std::iter::once(&LIGHT_EFFECTS).chain(&IMAGE_EFFECTS)
}

/// Les noms de tous les effets, dans l'ordre.
pub fn names() -> impl Iterator<Item = &'static str> {
    groups().flat_map(|(_, effects)| effects.iter().map(|(name, _)| *name))
}
