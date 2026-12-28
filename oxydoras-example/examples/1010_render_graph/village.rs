//! Le village, partagé avec les exemples 1015 et 1028.

use oxydoras_core::rendering::asset::Assets;
use oxydoras_core::glam::{Quat, Vec3};
use oxydoras_core::rendering::mesh::Shape;
use oxydoras_core::scene::{Appearance, Camera, Scene, Transform};

pub fn camera() -> Camera {
    let mut camera = Camera::new(Vec3::new(5.0, 4.5, 13.0));
    camera.look_at(Vec3::new(0.0, 1.0, 0.0));
    camera
}

/// Des maisons autour d'un arbre, faites de cubes et de sphères.
pub fn spawn(scene: &mut Scene, assets: &Assets) {
    let (cube, sphere) = (assets.meshes.shape(Shape::Cube), assets.meshes.shape(Shape::Sphere));
    let color = |red, green, blue| assets.materials.color(Vec3::new(red, green, blue));
    let (grass, wall, roof, door, trunk, leaves) = (color(0.3, 0.5, 0.2), color(0.8, 0.75, 0.6), color(0.6, 0.2, 0.12), color(0.25, 0.13, 0.07), color(0.3, 0.18, 0.08), color(0.15, 0.4, 0.12));
    let mut spawn = |mesh, material, transform: Transform| _ = scene.world_mut().spawn((Appearance::new(mesh, material), transform));

    spawn(cube, grass, Transform::from_translation(Vec3::Y * -0.1).with_scale(Vec3::new(60.0, 0.2, 60.0)));
    spawn(cube, trunk, Transform::from_translation(Vec3::Y).with_scale(Vec3::new(0.4, 2.0, 0.4)));
    for (x, y, z, size) in [(0.0, 2.8, 0.0, 2.2), (0.7, 2.3, 0.4, 1.5), (-0.7, 2.4, -0.2, 1.6)] {
        spawn(sphere, leaves, Transform::from_translation(Vec3::new(x, y, z)).with_scale(Vec3::splat(size)));
    }

    for (x, z, angle) in [(-5.0, -2.0, 0.5_f32), (-1.0, -6.0, 0.1), (4.5, -4.0, -0.5), (-7.5, -8.0, 0.4), (8.0, -9.0, -0.3)] {
        let turn = Quat::from_rotation_y(angle);
        let place = |offset: Vec3| Transform::from_translation(Vec3::new(x, 0.0, z) + turn * offset).with_rotation(turn);
        spawn(cube, wall, place(Vec3::Y).with_scale(Vec3::new(3.0, 2.0, 2.4)));
        // Un cube posé sur une arête, à moitié caché par les murs.
        let tilt = Quat::from_rotation_x(45_f32.to_radians());
        spawn(cube, roof, place(Vec3::Y * 2.0).with_rotation(turn * tilt).with_scale(Vec3::new(3.3, 1.8, 1.8)));
        spawn(cube, door, place(Vec3::new(0.0, 0.7, 1.2)).with_scale(Vec3::new(0.7, 1.4, 0.1)));
    }
}
