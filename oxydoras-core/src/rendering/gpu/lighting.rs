use bytemuck::NoUninit;
use glam::Vec3;
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use crate::rendering::{FrameSlice, RenderFrame};
use crate::scene::{Camera, LightKind, LightView};

/// Le début du buffer, tel que `lighting.glsl` le lit. Les lumières suivent.
#[repr(C)]
#[derive(Clone, Copy, NoUninit)]
struct Header {
    camera_position: Vec3,
    light_count: u32,
    ambient_light: Vec3,
    padding: u32,
}

/// Une lumière. Même disposition que `Light` dans `lighting.glsl`.
#[repr(C)]
#[derive(Clone, Copy, NoUninit)]
struct GpuLight {
    position: Vec3,
    /// 1 divisé par le carré de la portée.
    inverse_square_range: f32,
    /// Intensité comprise.
    color: Vec3,
    cone_scale: f32,
    direction: Vec3,
    cone_offset: f32,
    is_directional: u32,
    padding: [u32; 3],
}

impl GpuLight {
    /// `None` si elle n'éclaire rien.
    fn new(&LightView { position, direction, light }: &LightView) -> Option<Self> {
        // Sans cône, `cos * 0 + 1` vaut toujours 1 : le shader n'a pas de cas à part pour une ampoule.
        let (range, cone_scale, cone_offset) = match light.kind {
            LightKind::Directional => (f32::INFINITY, 0.0, 1.0),
            LightKind::Point { range } => (range, 0.0, 1.0),
            LightKind::Spot { range, inner_angle, outer_angle } => {
                // Le cosinus vaut 1 dans l'axe et diminue vers le bord. Ces deux nombres le ramènent de 0 au bord à 1 dans l'angle intérieur, et
                // évitent ainsi au shader de calculer des angles. Le `max` empêche une division par zéro quand les deux angles sont égaux.
                let scale = 1.0 / (inner_angle.cos() - outer_angle.cos()).max(0.001);
                (range, scale, -outer_angle.cos() * scale)
            }
        };
        let is_lit = range > 0.0; // faux aussi pour un NaN
        is_lit.then(|| Self {
            position,
            inverse_square_range: 1.0 / (range * range),
            color: light.color * light.intensity,
            cone_scale,
            direction,
            cone_offset,
            is_directional: u32::from(light.kind == LightKind::Directional),
            padding: [0; 3],
        })
    }
}

/// Envoie au GPU de quoi éclairer la scène vue par `camera` : les lumières de la [`SceneView`](crate::scene::SceneView), sa lumière ambiante, et la
/// place de la caméra, dont dépendent les reflets. Le tout va dans un seul storage buffer, valable pendant cette frame.
///
/// Le calcul est dans `oxydoras-core/shaders/lighting.glsl`, que le fragment shader du jeu inclut :
///
/// ```glsl
/// #extension GL_GOOGLE_include_directive : require
/// #define LIGHTING_BINDING 3 // dans le set 0, sauf si LIGHTING_SET est défini aussi
/// #include "lighting.glsl"
///
/// // `material` : le matériau de l'objet.
/// vec3 light = reflected_light(Surface(world_position, world_normal, base_color, material.metallic, material.roughness));
/// pixel = vec4(light + material.emissive, 1.0);
/// ```
///
/// Pour compiler le shader : `glslangValidator -V -Ioxydoras-core/shaders …`, depuis la racine du dépôt.
///
/// Dans la passe :
///
/// ```no_run
/// use oxydoras_core::error::GameError;
/// use oxydoras_core::rendering::{RenderFrame, push_lighting};
/// use oxydoras_ext_vulkan::toolkit::descriptor_set::DescriptorSet;
///
/// fn link_lighting(frame: &RenderFrame, frame_set: &DescriptorSet) -> Result<(), GameError> {
///     frame_set.link(3, &push_lighting(frame, frame.view.cameras.main())?)?; // un storage buffer, lu par le fragment shader
///     Ok(())
/// }
/// ```
///
/// Chaque pixel parcourt toutes les lumières : en garder une vingtaine au plus.
pub fn push_lighting<'a>(frame: &RenderFrame<'a>, camera: &Camera) -> Result<FrameSlice<'a>, VkError> {
    let lights: Vec<GpuLight> = frame.view.lights.iter().filter_map(GpuLight::new).collect();
    let header = Header {
        camera_position: camera.position,
        light_count: lights.len() as u32,
        ambient_light: frame.view.ambient_light,
        padding: 0,
    };
    // Deux types à la suite dans le même buffer : on les envoie en octets.
    let mut bytes = bytemuck::bytes_of(&header).to_vec();
    bytes.extend_from_slice(bytemuck::cast_slice(&lights));
    frame.arena.push(&bytes)
}
