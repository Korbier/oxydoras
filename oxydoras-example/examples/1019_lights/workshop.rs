//! La scène : deux rangées de boules, et de quoi les éclairer.

use std::f32::consts::{FRAC_PI_4, TAU};

use bevy_ecs::prelude::*;
use oxydoras_core::glam::{EulerRot, Quat, Vec3};
use oxydoras_core::rendering::asset::{Assets, Material};
use oxydoras_core::rendering::mesh::{Mesh, Shape};
use oxydoras_core::scene::{Appearance, Camera, Light, Scene, SimulationStep, Transform};

const BALLS: usize = 7;
const PLASTIC: Vec3 = Vec3::new(0.7, 0.04, 0.03);
const GOLD: Vec3 = Vec3::new(1.0, 0.71, 0.29);
const BULB_COLORS: [Vec3; 2] = [Vec3::new(0.25, 0.5, 1.0), Vec3::new(1.0, 0.45, 0.15)];
const BULB_RANGE: f32 = 9.0;
const HEADLIGHT_RANGE: f32 = 14.0;

#[derive(Component)]
pub struct Sun;

#[derive(Component)]
pub struct Bulb;

#[derive(Component)]
pub struct Headlight;

/// Tourne sur lui-même, avec ce qui lui est attaché. En tours par seconde.
#[derive(Component)]
struct Spin(f32);

/// Va et vient de gauche à droite. Contient le temps écoulé, en secondes.
#[derive(Component)]
struct Patrol(f32);

fn spin(step: Res<SimulationStep>, mut spinning: Query<(&Spin, &mut Transform)>) {
    for (spin, mut transform) in &mut spinning {
        transform.rotate(Quat::from_rotation_y(spin.0 * TAU * step.0.as_secs_f32()));
    }
}

fn patrol(step: Res<SimulationStep>, mut patrolling: Query<(&mut Patrol, &mut Transform)>) {
    for (mut patrol, mut transform) in &mut patrolling {
        patrol.0 += step.0.as_secs_f32();
        transform.translation.x = 5.0 * (patrol.0 * 0.5).sin();
    }
}

pub fn camera() -> Camera {
    let mut camera = Camera::new(Vec3::new(0.0, 4.2, 9.5));
    camera.look_at(Vec3::new(0.0, 1.0, 0.0));
    camera
}

/// `angle` : entre l'axe et le bord du cône, en radians.
pub fn headlight(intensity: f32, angle: f32) -> Light {
    Light::spot(Vec3::new(1.0, 0.95, 0.8), intensity, HEADLIGHT_RANGE, angle)
}

pub fn spawn(scene: &mut Scene, assets: &Assets) {
    // `chain` : les deux systèmes modifient des `Transform`, il faut donc choisir l'ordre.
    scene.add_systems((spin, patrol).chain());
    let world = scene.world_mut();

    // Plus de bandes que `Shape::Sphere` : un petit reflet montrerait les triangles.
    let ball = assets.meshes.add(Mesh::sphere(48)).expect("une sphère est un mesh valide");
    let cube = assets.meshes.shape(Shape::Cube);
    let color = |color, roughness| assets.materials.add(Material { base_color: color, roughness, ..Default::default() });

    let ground = Appearance::new(cube, color(Vec3::splat(0.3), 0.7));
    world.spawn((ground, Transform::from_translation(Vec3::new(0.0, -0.1, 0.0)).with_scale(Vec3::new(18.0, 0.2, 14.0))));
    let step = Appearance::new(cube, color(Vec3::splat(0.2), 0.7));
    world.spawn((step, Transform::from_translation(Vec3::new(0.0, 0.5, -2.2)).with_scale(Vec3::new(14.0, 1.0, 1.8))));

    for index in 0..BALLS {
        let roughness = index as f32 / (BALLS - 1) as f32;
        let x = (index as f32 - (BALLS - 1) as f32 / 2.0) * 1.8;
        let plastic = assets.materials.add(Material { base_color: PLASTIC, roughness, ..Default::default() });
        let gold = assets.materials.add(Material { base_color: GOLD, metallic: 1.0, roughness, ..Default::default() });
        world.spawn((Appearance::new(ball, plastic), Transform::from_translation(Vec3::new(x, 0.75, 0.0)).with_scale(Vec3::splat(1.5))));
        world.spawn((Appearance::new(ball, gold), Transform::from_translation(Vec3::new(x, 1.75, -2.2)).with_scale(Vec3::splat(1.5))));
    }

    // Le soleil. Sa place ne compte pas, seulement sa rotation : il éclaire vers -Z, tourné ici vers le bas et vers la droite.
    world.spawn((Sun, Light::directional(Vec3::new(1.0, 0.96, 0.9), 0.0), Transform::default().with_rotation(Quat::from_euler(EulerRot::YXZ, -0.6, -FRAC_PI_4, 0.0))));

    // Deux ampoules, attachées à un axe invisible qui tourne.
    let axis = world.spawn((Spin(0.08), Transform::from_translation(Vec3::new(0.0, 2.6, 0.0)))).id();
    for (color, side) in BULB_COLORS.into_iter().zip([-1.0, 1.0]) {
        // La lumière ne se voit pas elle-même : c'est le matériau qui montre l'ampoule.
        let glass = assets.materials.add(Material { base_color: Vec3::ZERO, emissive: color * 4.0, ..Default::default() });
        let place = Transform::from_translation(Vec3::X * side * 4.0).with_scale(Vec3::splat(0.25));
        world.spawn((Bulb, Light::point(color, 0.0, BULB_RANGE), Appearance::new(ball, glass), place, ChildOf(axis)));
    }

    // Un robot, et son phare. Le robot avance, et le phare le suit sans une ligne de code.
    let robot = world.spawn((Patrol(0.0), Transform::from_translation(Vec3::new(0.0, 0.0, 4.5)))).id();
    let body = Appearance::new(cube, color(Vec3::new(0.15, 0.3, 0.2), 0.4));
    world.spawn((body, Transform::from_translation(Vec3::Y * 0.4).with_scale(Vec3::new(0.9, 0.6, 0.9)), ChildOf(robot)));
    let place = Transform::from_translation(Vec3::new(0.0, 0.9, -0.5)).with_rotation(Quat::from_rotation_x(-0.12));
    world.spawn((Headlight, headlight(0.0, FRAC_PI_4), place, ChildOf(robot)));
}
