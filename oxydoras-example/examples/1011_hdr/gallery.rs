//! Un mur, quatre lampes et des boules de couleur. Partagé avec l'exemple 1012.

use oxydoras_core::rendering::asset::{Assets, Material};
use oxydoras_core::glam::Vec3;
use oxydoras_core::rendering::mesh::Shape;
use oxydoras_core::scene::{Appearance, Camera, Scene, Transform};

use crate::lit_scene_pass::Lamp;

/// Une par alcôve, de gauche à droite.
const LAMP_POWERS: [f32; 4] = [1.0, 4.0, 15.0, 50.0];
const LAMP_COLOR: Vec3 = Vec3::new(1.0, 0.93, 0.82);

/// Ce que le shader doit savoir des lampes.
pub fn lamps() -> Vec<Lamp> {
    LAMP_POWERS.into_iter().enumerate().map(|(index, power)| Lamp::new(lamp_position(index), LAMP_COLOR * power)).collect()
}

/// Face au mur.
pub fn camera() -> Camera {
    let mut camera = Camera::new(Vec3::new(0.0, 2.8, 11.0));
    camera.look_at(Vec3::new(0.0, 1.4, 0.0));
    camera
}

fn lamp_position(index: usize) -> Vec3 {
    Vec3::new(index as f32 * 6.0 - 9.0, 3.0, 0.3)
}

/// Un long mur blanc, avec une lampe et trois boules de couleur dans chaque alcôve.
pub fn spawn(scene: &mut Scene, assets: &Assets) {
    let (cube, sphere) = (assets.meshes.shape(Shape::Cube), assets.meshes.shape(Shape::Sphere));
    let color = |red, green, blue| assets.materials.color(Vec3::new(red, green, blue));
    let (ground, wall, balls) = (color(0.25, 0.25, 0.27), color(0.7, 0.7, 0.7), [color(0.8, 0.08, 0.05), color(0.9, 0.45, 0.05), color(0.08, 0.25, 0.8)]);
    let mut spawn = |mesh, material, position: Vec3, scale: Vec3| _ = scene.world_mut().spawn((Appearance::new(mesh, material), Transform::from_translation(position).with_scale(scale)));

    spawn(cube, ground, Vec3::new(0.0, -0.1, 2.0), Vec3::new(24.4, 0.2, 8.0));
    spawn(cube, wall, Vec3::new(0.0, 2.0, -2.0), Vec3::new(24.4, 4.0, 0.2));
    for side in 0..5 {
        spawn(cube, wall, Vec3::new(side as f32 * 6.0 - 12.0, 2.0, -0.5), Vec3::new(0.2, 4.0, 3.0));
    }
    for (index, power) in LAMP_POWERS.into_iter().enumerate() {
        let lamp = lamp_position(index);
        let bulb = assets.materials.add(Material { base_color: Vec3::ZERO, emissive: LAMP_COLOR * power, ..Default::default() });
        spawn(sphere, bulb, lamp, Vec3::splat(0.35));
        for (place, ball) in balls.into_iter().enumerate() {
            spawn(sphere, ball, Vec3::new(lamp.x + (place as f32 - 1.0) * 1.7, 0.7, -0.4), Vec3::splat(1.4));
        }
    }
}
