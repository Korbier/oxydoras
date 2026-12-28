//! Exemple : éclairer une scène.
//!
//! Une lumière est un composant `Light`, posé sur une entité : son `Transform` donne sa place et sa direction. Le rendu l'envoie au GPU avec
//! `push_lighting`, et le shader calcule l'éclairage avec `lighting.glsl`. Le test relit des pixels pour vérifier chaque sorte de lumière.

mod common;
#[path = "common/picture.rs"]
mod picture;

use std::f32::consts::{FRAC_PI_2, FRAC_PI_3};
use std::path::Path;
use std::time::Duration;

use bevy_ecs::prelude::ChildOf;
use bytemuck::NoUninit;
use oxydoras_core::error::{CoreError, GameError};
use oxydoras_core::glam::{Quat, Vec3};
use oxydoras_core::rendering::{RenderContext, RenderFrame, Renderer, push_lighting};
use oxydoras_core::scene::{Camera, Cameras, Hidden, Light, LightKind, LightView, Scene, SceneView, Transform};
use oxydoras_ext_vulkan::toolkit::context::device::DeviceDescription;
use oxydoras_ext_vulkan::toolkit::descriptor_set::DescriptorSet;
use oxydoras_ext_vulkan::toolkit::descriptor_set::descriptor_pool::{DescriptorPool, DescriptorPoolDescription};
use oxydoras_ext_vulkan::toolkit::descriptor_set::descriptor_set_layout::DescriptorSetLayout;
use oxydoras_ext_vulkan::toolkit::pipeline::pipeline_layout::{PipelineLayout, PipelineLayoutDescription};
use oxydoras_ext_vulkan::toolkit::pipeline::{Pipeline, PipelineDescription};
use oxydoras_ext_vulkan::toolkit::vk::{VkDescriptorSetLayoutBinding, VkDescriptorType, VkShaderStageFlags};
use picture::{FORMAT, Picture, draw_views};

fn lights(scene: &mut Scene, interpolation: f32) -> Vec<LightView> {
    let mut view = SceneView::default();
    scene.build_view(interpolation, &mut view);
    view.lights
}

/// Le phare d'un mech : il avance, se tourne et s'éteint avec lui.
#[test]
fn a_light_follows_its_parent() {
    let mut scene = Scene::new();
    let quarter_turn = Transform::from_translation(Vec3::X * 10.0).with_rotation(Quat::from_rotation_y(FRAC_PI_2)).with_scale(Vec3::splat(2.0));
    let mech = scene.world_mut().spawn(quarter_turn).id();
    scene.world_mut().spawn((Light::spot(Vec3::ONE, 5.0, 20.0, 0.4), Transform::from_translation(Vec3::Y), ChildOf(mech)));

    let [headlight] = lights(&mut scene, 1.0)[..] else { panic!("une seule lumière") };
    assert!(headlight.position.abs_diff_eq(Vec3::new(10.0, 2.0, 0.0), 1e-5), "{headlight:?}");
    assert!(headlight.direction.abs_diff_eq(Vec3::NEG_X, 1e-5), "vers la gauche, et de longueur 1 malgré l'échelle : {headlight:?}");

    scene.world_mut().entity_mut(mech).insert(Hidden);
    assert!(lights(&mut scene, 1.0).is_empty());
}

#[test]
fn a_light_moves_smoothly_between_two_steps() {
    let mut scene = Scene::new();
    let bulb = scene.world_mut().spawn(Light::point(Vec3::ONE, 1.0, 5.0)).id();
    scene.update(Duration::from_millis(16)); // retient l'ancienne place
    scene.world_mut().entity_mut(bulb).insert(Transform::from_translation(Vec3::X * 4.0));
    assert_eq!(lights(&mut scene, 0.25)[0].position, Vec3::X);
}

const FRAGMENT: VkShaderStageFlags = VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT;
const SHADERS: [(&str, VkShaderStageFlags); 2] =
    [(concat!(env!("CARGO_MANIFEST_DIR"), "/src/rendering/passes/shaders/full_screen.vert.spv"), VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT), (concat!(env!("CARGO_MANIFEST_DIR"), "/tests/shaders/lighting.frag.spv"), FRAGMENT)];

/// Un point d'une surface. Le test en dessine un par pixel, sans mesh.
#[repr(C)]
#[derive(Clone, Copy, NoUninit)]
struct Point {
    position: Vec3,
    metallic: f32,
    normal: Vec3,
    roughness: f32,
    base_color: Vec3,
    occlusion: f32,
}

/// Blanc, mat, à l'origine et tourné vers la caméra.
const WHITE: Point = Point { position: Vec3::ZERO, metallic: 0.0, normal: Vec3::Z, roughness: 1.0, base_color: Vec3::ONE, occlusion: 1.0 };

struct PointRenderer {
    points: Vec<Point>,
    frame_sets: Vec<DescriptorSet>,
    layout: PipelineLayout,
    pipeline: Pipeline,
    picture: Picture,
}

impl PointRenderer {
    fn new(context: &RenderContext, points: Vec<Point>, picture: Picture) -> Result<Self, GameError> {
        let storage = |binding| VkDescriptorSetLayoutBinding::new(binding, VkDescriptorType::VK_DESCRIPTOR_TYPE_STORAGE_BUFFER, FRAGMENT);
        let set_layout = DescriptorSetLayout::new(context.device, &[storage(0), storage(1)])?;
        let pool = DescriptorPool::new(context.device, &DescriptorPoolDescription::default())?;
        let layout = PipelineLayout::new(context.device, &PipelineLayoutDescription { set_layouts: &[&set_layout], push_constant_ranges: &[] })?;
        let description = PipelineDescription {
            shaders: &SHADERS.map(|(path, stage)| (Path::new(path), stage)),
            rendering_color_attachment_formats: &[FORMAT],
            ..Default::default()
        };
        Ok(Self {
            points,
            frame_sets: (0..context.frames_in_flight).map(|_| pool.allocate_descriptor_set(&set_layout)).collect::<Result<_, _>>()?,
            pipeline: Pipeline::new(context.device, &layout, &description)?,
            layout,
            picture,
        })
    }
}

impl Renderer for PointRenderer {
    fn render(&mut self, frame: &RenderFrame) -> Result<(), GameError> {
        let frame_set = &self.frame_sets[frame.index];
        frame_set.link(0, &frame.arena.push(&self.points)?)?;
        frame_set.link(1, &push_lighting(frame, frame.view.cameras.main())?)?;

        self.picture.begin(frame)?;
        frame.commands.bind_graphic_pipeline(&self.pipeline);
        frame.commands.bind_graphic_descriptor_sets(&self.layout, 0, &[frame_set], &[]);
        frame.commands.draw(3, 1, 0, 0);
        self.picture.end(frame);
        Ok(())
    }
}

/// La lumière renvoyée par chaque point vers une caméra placée 10 m devant l'origine. `None` sans surface de test.
fn reflected<const N: usize>(ambient_light: Vec3, lights: &[(Light, Transform)], points: [Point; N]) -> Result<Option<[[u8; 3]; N]>, CoreError> {
    let mut scene = Scene::new();
    scene.world_mut().spawn_batch(lights.to_vec());
    let mut view = SceneView { ambient_light, cameras: Cameras::new(Camera::new(Vec3::Z * 10.0)), ..Default::default() };
    scene.build_view(1.0, &mut view);

    let create = move |context: &RenderContext, _, picture| PointRenderer::new(context, points.to_vec(), picture);
    let pixels = draw_views(DeviceDescription::default(), (N as u32, 1), create, |_, draw| draw(&view))?;
    Ok(pixels.map(|pixels| std::array::from_fn(|index| [pixels[index][0], pixels[index][1], pixels[index][2]])))
}

#[track_caller]
fn assert_close<const N: usize>(result: Option<[[u8; 3]; N]>, expected: [[u8; 3]; N]) {
    let Some(result) = result else { return };
    let close = result.as_flattened().iter().zip(expected.as_flattened()).all(|(value, expected)| value.abs_diff(*expected) <= 1);
    assert!(close, "{result:?} au lieu de {expected:?}");
}

/// Posée devant l'origine, elle l'éclaire de face.
fn in_front(distance: f32) -> Transform {
    Transform::from_translation(Vec3::Z * distance)
}

// Une surface mate et blanche renvoie 1,04 fois la lumière reçue de face : 1 par sa couleur, et 0,04 par son reflet. Les autres couleurs
// attendues suivent les formules de `lighting.glsl`, multipliées par 255.

#[test]
fn a_directional_light_depends_on_the_angle_only() -> Result<(), CoreError> {
    let tilted = Point { normal: Quat::from_rotation_y(FRAC_PI_3) * Vec3::Z, ..WHITE };
    let from_behind = Point { normal: Vec3::NEG_Z, ..WHITE };
    let far = Point { position: Vec3::new(0.0, 0.0, -500.0), ..WHITE };
    let sun = (Light::directional(Vec3::ONE, 0.5), Transform::default()); // sans rotation, vers -Z
    // À 60°, la moitié. De dos, il ne reste que l'ambiant.
    assert_close(reflected(Vec3::splat(0.1), &[sun], [WHITE, tilted, from_behind, far])?, [[158; 3], [92; 3], [26; 3], [158; 3]]);
    Ok(())
}

#[test]
fn a_point_light_fades_until_its_range() -> Result<(), CoreError> {
    let at = |z| Point { position: Vec3::Z * z, ..WHITE };
    let bulb = (Light::point(Vec3::new(0.8, 0.4, 0.0), 1.0, 4.0), in_front(1.0));
    // À 1 m, à 2 m, à la portée et au-delà.
    assert_close(reflected(Vec3::ZERO, &[bulb], [at(0.0), at(-1.0), at(-3.0), at(-9.0)])?, [[211, 105, 0], [47, 23, 0], [0; 3], [0; 3]]);
    Ok(())
}

#[test]
fn a_spot_light_stays_in_its_cone() -> Result<(), CoreError> {
    let at_angle = |angle: f32| Point { position: Vec3::X * angle.tan(), normal: Vec3::Z, ..WHITE };
    let kind = LightKind::Spot { range: 100.0, inner_angle: 0.2, outer_angle: 0.4 };
    let spot = (Light { color: Vec3::ONE, intensity: 0.9, kind }, in_front(1.0));
    let Some([center, inside, edge, outside]) = reflected(Vec3::ZERO, &[spot], [at_angle(0.0), at_angle(0.19), at_angle(0.3), at_angle(0.41)])? else {
        return Ok(());
    };
    assert!(center[0].abs_diff(239) <= 1, "{center:?}");
    assert!(inside[0] > 210, "aussi fort dans tout le cône intérieur, à l'angle et à la distance près : {inside:?}");
    assert!(edge[0] > 0 && edge[0] < inside[0] / 2, "le bord est flou : {edge:?}");
    assert_eq!(outside, [0; 3]);
    Ok(())
}

/// Un cône au bord net, ou une portée nulle : aucune division par zéro.
#[test]
fn extreme_lights_do_not_break_the_image() -> Result<(), CoreError> {
    let sharp = LightKind::Spot { range: 100.0, inner_angle: 0.3, outer_angle: 0.3 };
    let lights = [
        (Light { color: Vec3::ONE, intensity: 0.5, kind: sharp }, in_front(1.0)),
        (Light::point(Vec3::ONE, 100.0, 0.0), in_front(1.0)),
        (Light::point(Vec3::ONE, 0.0, 5.0), Transform::default()), // éteinte, exactement sur la surface
        (Light::directional(Vec3::ONE, 0.0), Transform::default().with_scale(Vec3::ZERO)),
    ];
    assert_close(reflected(Vec3::ZERO, &lights, [WHITE])?, [[133; 3]]);
    Ok(())
}

/// Plus une surface est lisse, plus son reflet est petit et fort. Celui d'un métal a sa couleur.
#[test]
fn roughness_and_metal_change_the_reflection() -> Result<(), CoreError> {
    let black = Point { base_color: Vec3::ZERO, ..WHITE };
    let slightly_tilted = Quat::from_rotation_y(0.3) * Vec3::Z;
    let points = [
        Point { roughness: 0.8, ..black },
        Point { roughness: 0.5, ..black },
        Point { roughness: 0.8, normal: slightly_tilted, ..black },
        Point { roughness: 0.2, normal: slightly_tilted, ..black },
        Point { roughness: 0.8, metallic: 1.0, base_color: Vec3::new(1.0, 0.5, 0.0), ..WHITE },
        Point { roughness: 0.2, metallic: 1.0, normal: slightly_tilted, ..WHITE },
    ];
    let sun = (Light::directional(Vec3::ONE, 0.4), Transform::default());
    let Some([rough, smooth, rough_aside, smooth_aside, metal, metal_aside]) = reflected(Vec3::ZERO, &[sun], points)? else {
        return Ok(());
    };
    assert!(smooth[0] > 2 * rough[0], "de face, le reflet d'une surface lisse est plus fort : {smooth:?}, {rough:?}");
    assert!(rough_aside[0] > 0 && smooth_aside == [0; 3], "à côté, il n'atteint plus la caméra : {smooth_aside:?}, {rough_aside:?}");
    assert!(metal[0].abs_diff(metal[1] * 2) <= 1 && metal[2] == 0, "{metal:?}");
    assert_eq!(metal_aside, [0; 3], "un métal n'a que des reflets");
    Ok(())
}

/// Dans l'ancien moteur, chaque lumière ajoutait sa part d'ambiant.
#[test]
fn the_ambient_light_does_not_depend_on_the_lights() -> Result<(), CoreError> {
    let shadow = [Point { normal: Vec3::NEG_Z, base_color: Vec3::new(1.0, 0.5, 0.0), ..WHITE }];
    let expected = [[51, 26, 0]];
    assert_close(reflected(Vec3::splat(0.2), &[], shadow)?, expected);
    assert_close(reflected(Vec3::splat(0.2), &[(Light::directional(Vec3::ONE, 1.0), Transform::default()); 5], shadow)?, expected);
    Ok(())
}

/// Le fond d'une rainure reste sombre dans l'ombre, mais une lampe peut l'éclairer comme le reste.
#[test]
fn the_occlusion_only_darkens_the_ambient_light() -> Result<(), CoreError> {
    let hollow = Point { occlusion: 0.5, ..WHITE };
    assert_close(reflected(Vec3::splat(0.4), &[], [WHITE, hollow])?, [[102; 3], [51; 3]]);
    let sun = [(Light::directional(Vec3::ONE, 0.5), Transform::default())];
    if let Some([open, hollow]) = reflected(Vec3::ZERO, &sun, [WHITE, hollow])? {
        assert!(open == hollow && open[0] > 0, "{open:?}, {hollow:?}");
    }
    Ok(())
}
