//! La scène : un village au coucher du soleil, avec de quoi montrer chaque effet. Des lampes pour le bloom, un soleil pour les rayons, du lointain
//! pour le brouillard, et des objets qui bougent.

use std::f32::consts::TAU;

use bevy_ecs::prelude::*;
use oxydoras_core::glam::{Quat, Vec3};
use oxydoras_core::rendering::asset::{Assets, Material};
use oxydoras_core::rendering::mesh::{Mesh, Shape};
use oxydoras_core::scene::{Appearance, Camera, Light, Scene, SimulationStep, Transform};

/// Vers le soleil. Bas sur l'horizon, au fond de l'image de départ.
const TO_SUN: Vec3 = Vec3::new(0.12, 0.17, -1.0);
const SUN_COLOR: Vec3 = Vec3::new(1.0, 0.62, 0.35);
const LAMP_COLOR: Vec3 = Vec3::new(1.0, 0.6, 0.25);

/// Tourne sur lui-même, avec ce qui lui est attaché. En tours par seconde.
#[derive(Component)]
struct Spin(f32);

fn spin(step: Res<SimulationStep>, mut spinning: Query<(&Spin, &mut Transform)>) {
    for (spin, mut transform) in &mut spinning {
        transform.rotate(Quat::from_rotation_y(spin.0 * TAU * step.0.as_secs_f32()));
    }
}

pub fn camera() -> Camera {
    let mut camera = Camera::new(Vec3::new(3.0, 3.2, 12.0));
    camera.look_at(Vec3::new(0.0, 1.9, 0.0));
    camera
}

pub fn spawn(scene: &mut Scene, assets: &Assets) {
    scene.add_systems(spin);
    let world = scene.world_mut();

    // Plus de bandes que `Shape::Sphere` : un petit reflet montrerait les triangles.
    let ball = assets.meshes.add(Mesh::sphere(48)).expect("une sphère est un mesh valide");
    let cube = assets.meshes.shape(Shape::Cube);
    let color = |red, green, blue| assets.materials.add(Material { base_color: Vec3::new(red, green, blue), roughness: 0.8, ..Default::default() });
    let glow = |light: Vec3| assets.materials.add(Material { base_color: Vec3::ZERO, emissive: light, ..Default::default() });
    let (grass, wall, roof, door, trunk, leaves) = (color(0.25, 0.4, 0.15), color(0.8, 0.72, 0.58), color(0.6, 0.17, 0.1), color(0.25, 0.13, 0.07), color(0.3, 0.18, 0.08), color(0.15, 0.4, 0.12));
    let (post, bulb, window) = (color(0.08, 0.08, 0.1), glow(LAMP_COLOR * 7.0), glow(LAMP_COLOR * 2.5));

    let mut spawn = |mesh, material, transform: Transform| _ = world.spawn((Appearance::new(mesh, material), transform));
    spawn(cube, grass, Transform::from_translation(Vec3::Y * -0.1).with_scale(Vec3::new(300.0, 0.2, 300.0)));

    // Un arbre au milieu, et d'autres jusqu'à l'horizon.
    let trees = [(0.0, -1.5, 1.0), (-11.0, -6.0, 1.3), (12.0, -14.0, 1.4), (-6.0, -22.0, 1.2), (3.0, -30.0, 1.5), (-20.0, -34.0, 1.6), (19.0, -40.0, 1.7), (-3.0, -55.0, 1.8), (32.0, -60.0, 2.0), (-34.0, -62.0, 2.0)];
    for (x, z, size) in trees {
        let place = |offset: Vec3, scale: Vec3| Transform::from_translation(Vec3::new(x, 0.0, z) + offset * size).with_scale(scale * size);
        spawn(cube, trunk, place(Vec3::Y, Vec3::new(0.4, 2.0, 0.4)));
        for (x, y, z, size) in [(0.0, 2.8, 0.0, 2.2), (0.7, 2.3, 0.4, 1.5), (-0.7, 2.4, -0.2, 1.6)] {
            spawn(ball, leaves, place(Vec3::new(x, y, z), Vec3::splat(size)));
        }
    }

    for (x, z, angle) in [(-5.5, -2.0, 0.5_f32), (-3.0, -9.0, 0.1), (5.5, -4.0, -0.5), (-10.0, -14.0, 0.4), (9.0, -20.0, -0.3), (-14.0, -26.0, 0.6)] {
        let turn = Quat::from_rotation_y(angle);
        let place = |offset: Vec3| Transform::from_translation(Vec3::new(x, 0.0, z) + turn * offset).with_rotation(turn);
        spawn(cube, wall, place(Vec3::Y).with_scale(Vec3::new(3.0, 2.0, 2.4)));
        // Un cube posé sur une arête, à moitié caché par les murs.
        let tilt = Quat::from_rotation_x(45_f32.to_radians());
        spawn(cube, roof, place(Vec3::Y * 2.0).with_rotation(turn * tilt).with_scale(Vec3::new(3.3, 1.8, 1.8)));
        spawn(cube, door, place(Vec3::new(0.0, 0.7, 1.2)).with_scale(Vec3::new(0.7, 1.4, 0.1)));
        for side in [-1.0, 1.0] {
            spawn(cube, window, place(Vec3::new(side, 1.1, 1.2)).with_scale(Vec3::new(0.5, 0.6, 0.06)));
        }
    }

    // Des lampadaires : l'ampoule montre la lumière, et `Light` éclaire autour.
    for (x, z) in [(-2.6, 2.5), (3.4, 1.5), (0.5, -7.0)] {
        let place = |height: f32| Transform::from_translation(Vec3::new(x, height, z));
        world.spawn((Appearance::new(cube, post), place(1.3).with_scale(Vec3::new(0.1, 2.6, 0.1))));
        world.spawn((Appearance::new(ball, bulb), Light::point(LAMP_COLOR, 7.0, 10.0), place(2.75).with_scale(Vec3::splat(0.35))));
    }

    // Le soleil : une boule très lumineuse, au loin, et la lumière qui vient de là.
    let to_sun = TO_SUN.normalize();
    let sunlight = Quat::from_rotation_arc(Vec3::NEG_Z, -to_sun);
    world.spawn((Light::directional(SUN_COLOR, 1.6), Transform::default().with_rotation(sunlight)));
    world.spawn((Appearance::new(ball, glow(SUN_COLOR * 14.0)), Transform::from_translation(to_sun * 600.0).with_scale(Vec3::splat(45.0))));

    // Un manège de boules de couleur autour de l'arbre.
    let axis = world.spawn((Spin(0.06), Transform::from_translation(Vec3::new(0.0, 0.5, -1.5)))).id();
    for (index, base_color) in [Vec3::new(0.8, 0.05, 0.05), Vec3::new(1.0, 0.71, 0.29), Vec3::new(0.05, 0.2, 0.8), Vec3::new(0.9, 0.9, 0.9), Vec3::new(0.4, 0.05, 0.6)].into_iter().enumerate() {
        // La deuxième est en or.
        let metallic = if index == 1 { 1.0 } else { 0.0 };
        let material = assets.materials.add(Material { base_color, metallic, roughness: 0.25, ..Default::default() });
        let angle = index as f32 / 5.0 * TAU;
        world.spawn((Appearance::new(ball, material), Transform::from_translation(Vec3::new(angle.cos(), 0.0, angle.sin()) * 2.6), ChildOf(axis)));
    }
}
