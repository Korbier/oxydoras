//! La lumière et la distance.

use glam::{Mat4, Vec3};
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::vk::VkFormat;
use crate::error::CoreError;
use crate::rendering::graph::{GraphImage, RenderGraph};
use crate::rendering::passes::FullScreenPass;
use crate::rendering::passes::effects::settings;
use crate::rendering::passes::full_screen::Settings;
use crate::rendering::{HDR_FORMAT, RenderContext, RenderFrame};
use crate::scene::{LightKind, SceneView};

/// Ce qu'il faut à `depth.glsl` pour retrouver une distance.
fn lens(frame: &RenderFrame) -> [f32; 4] {
    let projection = frame.view.cameras.main().projection;
    let half_height = (projection.vertical_fov * 0.5).tan();
    [half_height * frame.aspect_ratio(), half_height, projection.near, projection.far]
}

fn lens_settings(frame: &RenderFrame) -> Settings {
    settings(lens(frame).map(f32::to_bits))
}

/// La place du soleil dans l'image, de 0 à 1, et la force de ses rayons. Le soleil est la première lumière directionnelle.
fn sun(view: &SceneView, aspect_ratio: f32) -> [f32; 3] {
    let Some(sun) = view.lights.iter().find(|light| light.light.kind == LightKind::Directional) else {
        return [0.0; 3];
    };
    // Un 0 en dernier : une direction, donc un point infiniment loin.
    let clip = view.cameras.main().clip_from_world(aspect_ratio) * (-sun.direction).extend(0.0);
    if clip.w <= 0.0 {
        return [0.0; 3]; // derrière la caméra
    }
    let place = clip.truncate().truncate() / clip.w * 0.5 + 0.5;
    // Les rayons faiblissent quand il sort de l'image, au lieu de disparaître d'un coup.
    let outside = (place - place.clamp(glam::Vec2::ZERO, glam::Vec2::ONE)).length();
    [place.x, place.y, (1.0 - outside * 2.0).max(0.0)]
}

/// # La lumière et la distance
///
/// À placer avant [`tone_mapping`](Self::tone_mapping), sur la scène en [`HDR_FORMAT`] : c'est là que la lumière a encore sa vraie force.
impl FullScreenPass {
    /// Le bloom : ce qui brille déborde autour, comme un néon ou une lampe dans la nuit. Seulement ce qui dépasse 1, donc il faut une scène en HDR
    /// et des matériaux [`emissive`](crate::rendering::asset::Material::emissive).
    pub fn add_bloom<S>(context: &RenderContext, graph: &mut RenderGraph<S>, source: GraphImage, target: GraphImage) -> Result<(), CoreError> {
        const NAME: &str = "bloom";
        let bright = graph.create_reduced_image("ce qui brille", HDR_FORMAT, 2);
        let [narrow_half, narrow] = ["halo serré, à moitié", "halo serré"].map(|name| graph.create_reduced_image(name, HDR_FORMAT, 4));
        let [wide_half, wide] = ["halo large, à moitié", "halo large"].map(|name| graph.create_reduced_image(name, HDR_FORMAT, 8));

        graph.add_pass(Self::bright(context, NAME, 1.0, source, bright)?)?;
        // Le second flou part du premier : il est bien plus large, pour presque rien de plus.
        Self::add_gaussian(context, graph, NAME, 1.0 / 180.0, bright, narrow_half, narrow)?;
        Self::add_gaussian(context, graph, NAME, 1.0 / 60.0, narrow, wide_half, wide)?;
        graph.add_pass(Self::embedded(context, NAME, include_bytes!("../shaders/bloom.frag.spv"), &[source, narrow, wide], target)?)
    }

    /// Les rayons du soleil, quand quelque chose passe devant. Le soleil est la première lumière directionnelle de la scène, et il doit se voir :
    /// un ciel clair, ou un objet très lumineux à sa place.
    pub fn add_light_rays<S>(context: &RenderContext, graph: &mut RenderGraph<S>, source: GraphImage, target: GraphImage) -> Result<(), CoreError> {
        const NAME: &str = "rayons de lumière";
        let [bright, grainy, half, rays] = ["lumière du soleil", "rayons avec du grain", "rayons, à moitié", "rayons"].map(|name| graph.create_reduced_image(name, HDR_FORMAT, 2));
        graph.add_pass(Self::bright(context, NAME, 0.8, source, bright)?)?;
        let sun_settings = |frame: &RenderFrame| settings(sun(frame.view, frame.aspect_ratio()).map(f32::to_bits));
        graph.add_pass(Self::with_settings(context, NAME, include_bytes!("../shaders/light_rays.frag.spv"), &[bright], grainy, sun_settings)?)?;
        // Efface le grain du hasard mis dans `light_rays.frag`.
        Self::add_gaussian(context, graph, NAME, 1.0 / 540.0, grainy, half, rays)?;
        graph.add_pass(Self::embedded(context, NAME, include_bytes!("../shaders/add.frag.spv"), &[source, rays], target)?)
    }

    /// Des reflets dans l'objectif : une lumière vive laisse des taches colorées de l'autre côté de l'image, et un anneau.
    pub fn add_lens_flare<S>(context: &RenderContext, graph: &mut RenderGraph<S>, source: GraphImage, target: GraphImage) -> Result<(), CoreError> {
        const NAME: &str = "reflets d'objectif";
        let images = ["ce qui éblouit", "reflets nets", "reflets, à moitié", "reflets"];
        let [bright, sharp, half, soft] = images.map(|name| graph.create_reduced_image(name, HDR_FORMAT, 4));
        graph.add_pass(Self::bright(context, NAME, 2.0, source, bright)?)?;
        graph.add_pass(Self::embedded(context, NAME, include_bytes!("../shaders/lens_flare.frag.spv"), &[bright], sharp)?)?;
        Self::add_gaussian(context, graph, NAME, 1.0 / 180.0, sharp, half, soft)?;
        graph.add_pass(Self::embedded(context, NAME, include_bytes!("../shaders/add.frag.spv"), &[source, soft], target)?)
    }

    /// L'occlusion ambiante (*SSAO*) : les creux et les coins s'assombrissent, et les objets ont l'air posés sur le sol. En deux passes.
    ///
    /// Elle assombrit toute la lumière, pas seulement l'ambiante : l'effet ne reçoit que l'image finie.
    pub fn add_ambient_occlusion<S>(context: &RenderContext, graph: &mut RenderGraph<S>, source: GraphImage, depth: GraphImage, target: GraphImage) -> Result<(), CoreError> {
        const NAME: &str = "occlusion ambiante";
        let occlusion = graph.create_reduced_image("occlusion", VkFormat::VK_FORMAT_R8G8B8A8_UNORM, 2);
        graph.add_pass(Self::with_settings(context, NAME, include_bytes!("../shaders/ambient_occlusion.frag.spv"), &[depth], occlusion, lens_settings)?)?;
        graph.add_pass(Self::with_settings(context, NAME, include_bytes!("../shaders/occlusion_apply.frag.spv"), &[source, occlusion, depth], target, lens_settings)?)
    }

    /// Un trait noir autour des objets, d'après leur distance. [`outline`](Self::outline) suit la lumière, et souligne aussi les textures ; celui-ci
    /// ne voit que les objets, mais pas la limite entre deux objets qui se touchent.
    pub fn object_outline(context: &RenderContext, source: GraphImage, depth: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        Self::embedded(context, "contours des objets", include_bytes!("../shaders/object_outline.frag.spv"), &[source, depth], target)
    }

    /// Un brouillard qui cache le lointain. `distance`, en mètres : là où il cache presque les deux tiers de la lumière.
    ///
    /// Le ciel est au plus loin, donc tout à fait caché : donner à `color` la couleur du fond, ou s'en approcher.
    pub fn fog(context: &RenderContext, source: GraphImage, depth: GraphImage, target: GraphImage, color: Vec3, distance: f32) -> Result<Self, VkError> {
        // À zéro, le shader diviserait zéro par zéro.
        let distance = distance.max(0.001);
        Self::with_settings(context, "brouillard", include_bytes!("../shaders/fog.frag.spv"), &[source, depth], target, move |frame| {
            let [x, y, near, far] = lens(frame);
            settings([x, y, near, far, color.x, color.y, color.z, distance].map(f32::to_bits))
        })
    }

    /// La profondeur de champ : net à la distance de ce qui est au milieu de l'écran, flou devant et derrière.
    pub fn depth_of_field(context: &RenderContext, source: GraphImage, depth: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        Self::with_settings(context, "profondeur de champ", include_bytes!("../shaders/depth_of_field.frag.spv"), &[source, depth], target, lens_settings)
    }

    /// Le flou de mouvement : l'image s'étire quand la caméra tourne ou avance. Un objet qui bouge devant une caméra immobile reste net : l'effet
    /// ne connaît que la caméra.
    pub fn motion_blur(context: &RenderContext, source: GraphImage, depth: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        let mut previous: Option<Mat4> = None;
        Self::with_settings(context, "flou de mouvement", include_bytes!("../shaders/motion_blur.frag.spv"), &[source, depth], target, move |frame| {
            let current = frame.view.cameras.main().clip_from_world(frame.aspect_ratio());
            let previous = previous.replace(current).unwrap_or(current);
            (previous * current.inverse()).to_cols_array().map(f32::to_bits)
        })
    }

    /// Ce qui dépasse `threshold`, et du noir ailleurs.
    fn bright(context: &RenderContext, name: &str, threshold: f32, source: GraphImage, target: GraphImage) -> Result<Self, VkError> {
        Self::with_settings(context, name, include_bytes!("../shaders/bright.frag.spv"), &[source], target, move |_| settings([threshold.to_bits()]))
    }
}
