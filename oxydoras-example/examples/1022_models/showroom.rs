use std::f32::consts::FRAC_PI_4;
use std::time::Duration;

use bevy_ecs::prelude::*;
use oxydoras_core::application::game_state::{FrameContext, GameState, GameStateCommands};
use oxydoras_core::error::{CoreError, GameError};
use oxydoras_core::glam::{Quat, Vec3};
use oxydoras_core::input::KeyCode;
use oxydoras_core::rendering::asset::{Assets, Material};
use oxydoras_core::rendering::mesh::Shape;
use oxydoras_core::scene::{Appearance, Camera, Cameras, FreeCameraController, Light, Model, ModelFile, Scene, SceneView, SimulationStep, Transform};

/// Tous les modèles sont mis à cette taille, en mètres : un avocat de 6 cm se voit aussi bien qu'un château.
const SIZE: f32 = 2.0;

/// Tourne sur lui-même, en radians par seconde.
#[derive(Component)]
struct Spin(f32);

/// Les modèles s'arrêtent quand il vaut `true`.
#[derive(Resource)]
struct Paused(bool);

fn spin(step: Res<SimulationStep>, paused: Res<Paused>, mut spinning: Query<(&Spin, &mut Transform)>) {
    if paused.0 {
        return;
    }
    for (spin, mut transform) in &mut spinning {
        transform.rotate(Quat::from_rotation_y(spin.0 * step.0.as_secs_f32()));
    }
}

/// Une salle d'exposition : un sol, des lumières, et des exemplaires du même modèle.
pub struct Showroom {
    scene: Scene,
    model: Model,
    /// Du modèle, tel qu'il est dans son fichier, à un modèle posé au centre du sol.
    fit: Transform,
    copies: usize,
    cameras: Cameras,
    controller: FreeCameraController,
}

impl Showroom {
    pub fn new(assets: &Assets, path: &str) -> Result<Self, CoreError> {
        let file = ModelFile::load(path)?;
        let (min, max) = file.bounds().unwrap_or((Vec3::ZERO, Vec3::ONE));
        let scale = SIZE / (max - min).max_element().max(f32::MIN_POSITIVE);
        let feet = Vec3::new((min.x + max.x) / 2.0, min.y, (min.z + max.z) / 2.0);
        let fit = Transform::from_translation(-feet * scale).with_scale(Vec3::splat(scale));
        let model = file.upload(assets)?;

        let mut scene = Scene::new();
        scene.add_systems(spin);
        furnish(&mut scene, assets);

        let mut camera = Camera::new(Vec3::new(0.9, 1.7, 3.9));
        camera.look_at(Vec3::Y * 0.9);
        let cameras = Cameras::new(camera);
        let controller = FreeCameraController::new(cameras.main_id());
        let mut showroom = Self { scene, model, fit, copies: 0, cameras, controller };
        showroom.add_copy();
        Ok(showroom)
    }

    /// Le premier au centre, puis un à droite, un à gauche, et ainsi de suite. Tous partagent les mêmes meshes et les mêmes textures.
    pub fn add_copy(&mut self) {
        let side = if self.copies.is_multiple_of(2) { -1.0 } else { 1.0 };
        let place = Vec3::X * side * self.copies.div_ceil(2) as f32 * SIZE * 1.2;
        self.copies += 1;

        let world = self.scene.world_mut();
        // Un plateau, qui tourne et qui porte le modèle.
        let stand = world.spawn((Transform::from_translation(place), Spin(0.5))).id();
        let root = self.model.spawn(world).root();
        world.entity_mut(root).insert((self.fit, ChildOf(stand)));
    }
}

fn furnish(scene: &mut Scene, assets: &Assets) {
    let world = scene.world_mut();
    world.insert_resource(Paused(false));
    let floor = assets.materials.add(Material { base_color: Vec3::splat(0.25), roughness: 0.8, ..Default::default() });
    world.spawn((Appearance::new(assets.meshes.shape(Shape::Cube), floor), Transform::from_translation(Vec3::Y * -0.1).with_scale(Vec3::new(40.0, 0.2, 40.0))));

    let mut lamp = |position, color, intensity| {
        world.spawn((Light::point(color, intensity, 15.0), Transform::from_translation(position)));
    };
    lamp(Vec3::new(2.5, 3.0, 2.5), Vec3::new(1.0, 0.85, 0.65), 14.0);
    lamp(Vec3::new(-3.0, 2.0, 1.0), Vec3::new(0.5, 0.7, 1.0), 8.0);
    world.spawn((Light::directional(Vec3::ONE, 1.2), Transform::default().with_rotation(Quat::from_rotation_y(0.4) * Quat::from_rotation_x(-FRAC_PI_4))));
}

impl GameState for Showroom {
    fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
        if frame.input.is_key_pressed(KeyCode::Escape) {
            commands.clear();
        }
        if frame.input.is_key_pressed(KeyCode::KeyN) {
            self.add_copy();
        }
        if frame.input.is_key_pressed(KeyCode::Space) {
            let mut paused = self.scene.world_mut().resource_mut::<Paused>();
            paused.0 = !paused.0;
        }
        self.controller.update(&mut self.cameras, &frame.input, frame.elapsed);
        Ok(())
    }

    fn update(&mut self, step: Duration, _commands: &mut GameStateCommands) -> Result<(), GameError> {
        self.scene.update(step);
        Ok(())
    }

    fn build_view(&mut self, interpolation: f32, view: &mut SceneView) -> Result<(), GameError> {
        view.cameras = self.cameras.clone();
        view.ambient_light = Vec3::splat(0.06);
        self.scene.build_view(interpolation, view);
        Ok(())
    }
}
