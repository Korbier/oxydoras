//! Exemple : ajouter chaque effet du moteur à un render graph, et le couper.
//!
//! Un effet simple lit une image et en écrit une autre. Certains lisent aussi la profondeur de la scène, et d'autres ajoutent plusieurs passes au
//! graphe. Dans tous les cas, un seul nom suffit pour les couper.

mod common;
#[path = "common/image_copy.rs"]
mod image_copy;
#[path = "common/picture.rs"]
mod picture;

use std::path::Path;
use std::time::Duration;

use image_copy::ImageCopy;
use oxydoras_core::error::{CoreError, GameError};
use oxydoras_core::glam::Vec3;
use oxydoras_core::rendering::graph::{GraphImage, Pass, PassFrame, RenderGraph};
use oxydoras_core::rendering::passes::FullScreenPass;
use oxydoras_core::rendering::{HDR_FORMAT, RenderContext, RenderFrame, Renderer};
use oxydoras_core::scene::{Camera, Cameras, Light, LightView, SceneView};
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::context::device::DeviceDescription;
use oxydoras_ext_vulkan::toolkit::pipeline::pipeline_layout::{PipelineLayout, PipelineLayoutDescription};
use oxydoras_ext_vulkan::toolkit::pipeline::{Pipeline, PipelineDescription};
use oxydoras_ext_vulkan::toolkit::vk::{VkPushConstantRange, VkShaderStageFlags};
use picture::{FORMAT, Picture, draw_views};

const VERTEX: VkShaderStageFlags = VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT;
const FRAGMENT: VkShaderStageFlags = VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT;
const PAINT_SHADERS: [(&str, VkShaderStageFlags); 2] = [(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/shaders/paint.vert.spv"), VERTEX), (concat!(env!("CARGO_MANIFEST_DIR"), "/tests/shaders/paint.frag.spv"), FRAGMENT)];
const COPY: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/shaders/copy.frag.spv");

const SIZE: (u32, u32) = (320, 180);

/// Un rectangle, à partir du coin en haut à gauche. Comme dans `paint.vert`.
#[repr(C)]
#[derive(Clone, Copy)]
struct Paint {
    color: [f32; 4],
    /// De 0 à 1.
    size: [f32; 2],
    /// 1 tout près, 0 au plus loin.
    depth: f32,
}

/// De gauche à droite : une lampe à 5 m, un mur orange à 10 m, un bleu à la même distance, et un gris 30 cm derrière. Le reste est du ciel.
const SCENE: [Paint; 4] = [
    Paint { color: [6.0, 5.0, 4.0, 1.0], size: [0.2, 0.3], depth: 0.02 },
    Paint { color: [0.8, 0.3, 0.1, 1.0], size: [0.4, 0.8], depth: 0.01 },
    Paint { color: [0.05, 0.1, 0.5, 1.0], size: [0.6, 0.8], depth: 0.01 },
    Paint { color: [0.4, 0.4, 0.4, 1.0], size: [0.7, 0.9], depth: 0.0097 },
];
const SKY: [f32; 4] = [0.2, 0.4, 0.6, 1.0];

/// Un point de chaque partie de la scène.
const ON_LAMP: (u32, u32) = (30, 25);
const ON_WALL: (u32, u32) = (100, 100);
const IN_SKY: (u32, u32) = (280, 90);

struct ScenePass {
    color: GraphImage,
    depth: GraphImage,
    layout: PipelineLayout,
    pipeline: Pipeline,
}

impl ScenePass {
    fn new(context: &RenderContext, color: GraphImage, depth: GraphImage) -> Result<Self, VkError> {
        let range = VkPushConstantRange { stage_flags: VERTEX | FRAGMENT, offset: 0, size: size_of::<Paint>() as u32 };
        let layout = PipelineLayout::new(context.device, &PipelineLayoutDescription { set_layouts: &[], push_constant_ranges: &[range] })?;
        let description = PipelineDescription {
            shaders: &PAINT_SHADERS.map(|(path, stage)| (Path::new(path), stage)),
            rendering_color_attachment_formats: &[color.format()],
            rendering_depth_attachment_format: depth.format(),
            ..Default::default()
        };
        Ok(Self { color, depth, pipeline: Pipeline::new(context.device, &layout, &description)?, layout })
    }
}

impl<S> Pass<S> for ScenePass {
    fn name(&self) -> &str {
        "scène"
    }

    fn writes(&self) -> Vec<GraphImage> {
        vec![self.color, self.depth]
    }

    fn record(&mut self, PassFrame { frame, .. }: &PassFrame, _shared: &S) -> Result<(), GameError> {
        frame.commands.bind_graphic_pipeline(&self.pipeline);
        // Du plus près au plus loin : la profondeur garde ce qui est déjà là.
        for paint in SCENE {
            frame.commands.push_constants(&self.layout, VERTEX | FRAGMENT, 0, &[paint]);
            frame.commands.draw(6, 1, 0, 0);
        }
        Ok(())
    }
}

/// Les trois façons d'ajouter un effet.
#[derive(Clone, Copy)]
#[allow(clippy::type_complexity)] // plus simple à lire en entier
enum Effect {
    Image(fn(&RenderContext, GraphImage, GraphImage) -> Result<FullScreenPass, VkError>),
    Depth(fn(&RenderContext, GraphImage, GraphImage, GraphImage) -> Result<FullScreenPass, VkError>),
    Passes(fn(&RenderContext, &mut RenderGraph, GraphImage, GraphImage, GraphImage) -> Result<(), CoreError>),
}

const FOG_COLOR: Vec3 = Vec3::new(0.6, 0.2, 0.1);
const FOG: Effect = Effect::Depth(|context, source, depth, target| FullScreenPass::fog(context, source, depth, target, FOG_COLOR, 10.0));
const BLOOM: Effect = Effect::Passes(|context, graph, source, _, target| FullScreenPass::add_bloom(context, graph, source, target));
const LIGHT_RAYS: Effect = Effect::Passes(|context, graph, source, _, target| FullScreenPass::add_light_rays(context, graph, source, target));

/// Tous, sauf le tone mapping, qui a son propre test.
const EFFECTS: [(&str, Effect); 42] = [
    ("occlusion ambiante", Effect::Passes(FullScreenPass::add_ambient_occlusion)),
    ("contours des objets", Effect::Depth(FullScreenPass::object_outline)),
    ("brouillard", FOG),
    ("profondeur de champ", Effect::Depth(FullScreenPass::depth_of_field)),
    ("flou de mouvement", Effect::Depth(FullScreenPass::motion_blur)),
    ("rayons de lumière", LIGHT_RAYS),
    ("bloom", BLOOM),
    ("reflets d'objectif", Effect::Passes(|context, graph, source, _, target| FullScreenPass::add_lens_flare(context, graph, source, target))),
    ("flou", Effect::Passes(|context, graph, source, _, target| FullScreenPass::add_blur(context, graph, source, target))),
    ("anticrénelage", Effect::Image(FullScreenPass::fxaa)),
    ("netteté", Effect::Image(FullScreenPass::sharpen)),
    ("flou de vitesse", Effect::Image(FullScreenPass::radial_blur)),
    ("maquette", Effect::Image(FullScreenPass::tilt_shift)),
    ("grand angle", Effect::Image(FullScreenPass::fisheye)),
    ("aberration chromatique", Effect::Image(FullScreenPass::chromatic_aberration)),
    ("vignette", Effect::Image(FullScreenPass::vignette)),
    ("grain de pellicule", Effect::Image(FullScreenPass::film_grain)),
    ("sous l'eau", Effect::Image(FullScreenPass::underwater)),
    ("pluie sur la vitre", Effect::Image(FullScreenPass::rain)),
    ("kaléidoscope", Effect::Image(FullScreenPass::kaleidoscope)),
    ("contours", Effect::Image(FullScreenPass::outline)),
    ("bande dessinée", Effect::Image(FullScreenPass::comic)),
    ("peinture à l'huile", Effect::Image(FullScreenPass::oil_painting)),
    ("vitrail", Effect::Image(FullScreenPass::stained_glass)),
    ("crayon", Effect::Image(FullScreenPass::pencil)),
    ("trame d'imprimerie", Effect::Image(FullScreenPass::halftone)),
    ("relief", Effect::Image(FullScreenPass::emboss)),
    ("néon", Effect::Image(FullScreenPass::neon)),
    ("cinéma", Effect::Image(FullScreenPass::cinema)),
    ("noir et blanc", Effect::Image(FullScreenPass::black_and_white)),
    ("vieille photo", Effect::Image(FullScreenPass::old_photo)),
    ("négatif", Effect::Image(FullScreenPass::negative)),
    ("vision nocturne", Effect::Image(FullScreenPass::night_vision)),
    ("vision thermique", Effect::Image(FullScreenPass::thermal_vision)),
    ("pixel art", Effect::Image(FullScreenPass::pixel_art)),
    ("console de poche", Effect::Image(FullScreenPass::game_boy)),
    ("un bit", Effect::Image(FullScreenPass::one_bit)),
    ("texte", Effect::Image(FullScreenPass::ascii)),
    ("mur de lampes", Effect::Image(FullScreenPass::led_wall)),
    ("panne", Effect::Image(FullScreenPass::glitch)),
    ("cassette vidéo", Effect::Image(FullScreenPass::vhs)),
    ("écran cathodique", Effect::Image(FullScreenPass::crt)),
];

struct EffectRenderer {
    graph: RenderGraph,
    result: GraphImage,
    copy: ImageCopy,
}

impl EffectRenderer {
    fn new(context: &RenderContext, picture: Picture, effect: Effect) -> Result<Self, GameError> {
        let mut graph = RenderGraph::new(context);
        let window = graph.window();
        let scene = graph.create_image("scène", HDR_FORMAT);
        // Celle du moteur, `graph.depth()`, ne se lit pas dans un shader.
        let depth = graph.create_image("profondeur lisible", context.depth_format);
        let result = graph.create_image("résultat", FORMAT);
        graph.set_background(scene, SKY);

        graph.add_pass(ScenePass::new(context, scene, depth)?)?;
        match effect {
            Effect::Image(create) => graph.add_pass(create(context, scene, result)?)?,
            Effect::Depth(create) => graph.add_pass(create(context, scene, depth, result)?)?,
            Effect::Passes(add) => add(context, &mut graph, scene, depth, result)?,
        }
        graph.add_pass(FullScreenPass::new(context, "affichage", Path::new(COPY), result, window)?)?;
        Ok(Self { graph, result, copy: ImageCopy::new(context, picture, COPY)? })
    }
}

impl Renderer for EffectRenderer {
    fn render(&mut self, frame: &RenderFrame) -> Result<(), GameError> {
        self.graph.execute(frame, &())?;
        self.copy.draw(frame, self.graph.image(self.result).expect("créée par `execute`"))
    }
}

type Pixels = Vec<[u8; 4]>;

fn at(pixels: &Pixels, (x, y): (u32, u32)) -> [u8; 4] {
    pixels[(y * SIZE.0 + x) as usize]
}

/// Une caméra qui tourne, un soleil devant elle, et le temps qui passe : de quoi montrer tous les effets.
fn lively_view(index: usize) -> SceneView {
    let mut view = SceneView { cameras: Cameras::new(Camera { yaw: index as f32 * 0.05, ..Default::default() }), ..Default::default() };
    // La lampe est à sa place dans l'image.
    let direction = -Vec3::new(-0.8, 0.42, -1.0).normalize();
    view.lights.push(LightView { position: Vec3::ZERO, direction, light: Light::directional(Vec3::ONE, 1.0) });
    view.frame.elapsed = Duration::from_millis(300);
    view
}

/// Dessine quatre frames, et renvoie la dernière. `None` sans surface de test.
fn draw(effect: Effect, view: impl Fn(usize) -> SceneView) -> Result<Option<Pixels>, CoreError> {
    let create = move |context: &RenderContext, _, picture| EffectRenderer::new(context, picture, effect);
    draw_views(DeviceDescription::default(), SIZE, create, |_, draw| (0..4).try_for_each(|index| draw(&view(index))))
}

/// La scène sans aucun effet.
fn plain() -> Result<Option<Pixels>, CoreError> {
    draw(EFFECTS[0].1, |_| SceneView { disabled_passes: [EFFECTS[0].0.to_string()].into(), ..Default::default() })
}

#[test]
fn every_effect_changes_the_picture_and_can_be_cut() -> Result<(), CoreError> {
    let Some(plain) = plain()? else { return Ok(()) };
    assert_eq!(at(&plain, IN_SKY), [51, 102, 153, 255]);
    for (name, effect) in EFFECTS {
        let shown = draw(effect, lively_view)?.unwrap();
        assert!(shown != plain, "« {name} » ne change rien");
        let cut = draw(effect, |index| SceneView { disabled_passes: [name.to_string()].into(), ..lively_view(index) })?.unwrap();
        assert!(cut == plain, "« {name} » coupé change encore l'image");
    }
    Ok(())
}

#[test]
fn bloom_spreads_bright_lights_only() -> Result<(), CoreError> {
    let (Some(plain), Some(bloom)) = (plain()?, draw(BLOOM, |_| SceneView::default())?) else { return Ok(()) };
    // Juste à droite de la lampe, sur le mur orange.
    let beside = (70, 25);
    assert!(at(&bloom, beside)[2] > at(&plain, beside)[2] + 10, "{:?}", at(&bloom, beside));
    assert_eq!(at(&bloom, IN_SKY), at(&plain, IN_SKY), "loin de la lampe, rien ne brille");
    Ok(())
}

#[test]
fn fog_hides_what_is_far() -> Result<(), CoreError> {
    let (Some(plain), Some(fog)) = (plain()?, draw(FOG, |_| SceneView::default())?) else { return Ok(()) };
    let expected = FOG_COLOR.to_array().map(|value| (value * 255.0).round() as u8);
    assert_eq!(at(&fog, IN_SKY)[..3], expected, "le ciel est caché en entier");
    // Au milieu du mur, donc presque en face de la caméra : 10 m, là où 63 % de la lumière est cachée.
    let middle = (159, 89);
    let (before, after) = (at(&plain, middle)[2] as f32, at(&fog, middle)[2] as f32);
    let hidden = (before - after) / (before - expected[2] as f32);
    assert!((0.61..0.66).contains(&hidden), "{hidden}");
    Ok(())
}

#[test]
fn object_outline_ignores_colors() -> Result<(), CoreError> {
    let (Some(plain), Some(outlined)) = (plain()?, draw(Effect::Depth(FullScreenPass::object_outline), |_| SceneView::default())?) else {
        return Ok(());
    };
    // Entre les deux murs, de couleurs différentes, mais à la même distance.
    assert_eq!(at(&outlined, (127, 100)), at(&plain, (127, 100)));
    assert_eq!(at(&outlined, (223, 100))[..3], [0, 0, 0], "entre le mur et le ciel");
    Ok(())
}

#[test]
fn motion_blur_needs_a_moving_camera() -> Result<(), CoreError> {
    let effect = Effect::Depth(FullScreenPass::motion_blur);
    let (Some(plain), Some(still)) = (plain()?, draw(effect, |_| SceneView::default())?) else { return Ok(()) };
    // Un écart d'un niveau vient des arrondis.
    assert!(still.iter().zip(&plain).all(|(a, b)| a.iter().zip(b).all(|(a, b)| a.abs_diff(*b) <= 1)));
    let moving = draw(effect, lively_view)?.unwrap();
    assert!(at(&moving, (188, 100)) != at(&plain, (188, 100)), "le bord du mur s'étire");
    Ok(())
}

#[test]
fn light_rays_need_a_sun() -> Result<(), CoreError> {
    let (Some(plain), Some(without_sun)) = (plain()?, draw(LIGHT_RAYS, |_| SceneView::default())?) else {
        return Ok(());
    };
    assert!(without_sun == plain);
    // Le soleil est derrière la caméra.
    let behind = |index| {
        let mut view = lively_view(index);
        view.lights[0].direction = -view.lights[0].direction;
        view
    };
    assert!(draw(LIGHT_RAYS, behind)?.unwrap() == plain);
    Ok(())
}

#[test]
fn color_effects_do_what_they_say() -> Result<(), CoreError> {
    let Some(grey) = draw(Effect::Image(FullScreenPass::black_and_white), |_| SceneView::default())? else {
        return Ok(());
    };
    assert!(grey.iter().all(|[red, green, blue, _]| red.abs_diff(*green) <= 1 && green.abs_diff(*blue) <= 1));

    let negative = draw(Effect::Image(FullScreenPass::negative), |_| SceneView::default())?.unwrap();
    assert_eq!(at(&negative, ON_LAMP)[..3], [0, 0, 0], "le blanc devient noir");
    let [red, _, blue, _] = at(&negative, ON_WALL);
    assert!(red < blue, "l'orange devient bleu");

    let mut colors = draw(Effect::Image(FullScreenPass::one_bit), |_| SceneView::default())?.unwrap();
    colors.sort_unstable();
    colors.dedup();
    assert_eq!(colors.len(), 2);
    Ok(())
}
