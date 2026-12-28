use std::collections::HashMap;
use std::f32::consts::FRAC_PI_4;
use std::time::Duration;

use bevy_ecs::prelude::*;
use oxydoras_core::application::game_state::{FrameContext, GameState, GameStateCommands};
use oxydoras_core::error::GameError;
use oxydoras_core::glam::{IVec2, Quat, Vec3};
use oxydoras_core::input::KeyCode;
use oxydoras_core::rendering::asset::{Assets, Handle, LoadingReport, Material, Texture};
use oxydoras_core::rendering::debug::ValueSender;
use oxydoras_core::rendering::mesh::Mesh;
use oxydoras_core::scene::{Appearance, Camera, Cameras, FreeCameraController, Light, Model, Scene, SceneView, SimulationStep, Transform};

const ROBOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/1022_models/robot.gltf");

/// Le côté d'une parcelle, en mètres.
const PARCEL_SIZE: f32 = 32.0;
/// Le mesh a autant de carrés de chaque côté.
const PARCEL_CELLS: u32 = 64;
/// Le côté de la texture, en pixels.
const TEXTURE_SIZE: u32 = 512;

/// Une parcelle est créée à moins de `NEAR` parcelles de la caméra, et détruite à plus de `FAR`. L'écart évite de recalculer sans cesse celles du bord
/// quand la caméra va et vient.
const NEAR: i32 = 3;
const FAR: i32 = 5;

/// Tourne sur lui-même, en radians par seconde. Un robot qui saccade montrerait que le jeu attend.
#[derive(Component)]
struct Spin(f32);

fn spin(step: Res<SimulationStep>, mut spinning: Query<(&Spin, &mut Transform)>) {
    for (spin, mut transform) in &mut spinning {
        transform.rotate(Quat::from_rotation_y(spin.0 * step.0.as_secs_f32()));
    }
}

/// La hauteur du sol, partout dans le monde : deux parcelles voisines se rejoignent donc sans marche.
fn height(x: f32, z: f32) -> f32 {
    (x * 0.05).sin() * (z * 0.04).cos() * 5.0 + (x * 0.13 + z * 0.11).sin() * 1.5 + (x * 0.31 - z * 0.27).sin() * 0.4
}

/// De l'herbe en bas, de la roche en haut, et des taches pour casser l'uniformité.
fn ground_color(x: f32, z: f32) -> [u8; 4] {
    let stains = ((x * 1.9).sin() * (z * 2.3).cos() + (x * 5.1 + z * 4.3).sin() * 0.5) * 0.12;
    let rock = ((height(x, z) + stains * 12.0) / 6.0).clamp(0.0, 1.0);
    let color = Vec3::new(0.24, 0.42, 0.16).lerp(Vec3::new(0.52, 0.48, 0.42), rock) * (1.0 + stains);
    let [red, green, blue] = (color * 255.0).to_array().map(|value| value as u8);
    [red, green, blue, 255]
}

/// Un morceau du monde, et tout ce qu'il faut libérer avec lui.
struct Parcel {
    /// Le sol. Son robot en est l'enfant.
    entity: Entity,
    mesh: Handle<Mesh>,
    texture: Handle<Texture>,
    material: Handle<Material>,
}

pub struct EndlessWorld {
    scene: Scene,
    parcels: HashMap<IVec2, Parcel>,
    robot: Model,
    assets: Assets,
    loading: ValueSender<LoadingReport>,
    cameras: Cameras,
    controller: FreeCameraController,
}

impl EndlessWorld {
    pub fn new(assets: Assets, loading: ValueSender<LoadingReport>) -> Self {
        let mut scene = Scene::new();
        scene.add_systems(spin);
        let sun = Quat::from_rotation_y(0.6) * Quat::from_rotation_x(-FRAC_PI_4);
        scene.world_mut().spawn((Light::directional(Vec3::new(1.0, 0.95, 0.85), 2.5), Transform::default().with_rotation(sun)));

        let mut camera = Camera::new(Vec3::new(0.0, 14.0, 0.0));
        camera.look_at(Vec3::new(0.0, 0.0, -35.0));
        let cameras = Cameras::new(camera);
        let controller = FreeCameraController { speed: 20.0, ..FreeCameraController::new(cameras.main_id()) };
        let robot = Model::declare_file(ROBOT, &assets);
        Self { scene, parcels: HashMap::new(), robot, assets, loading, cameras, controller }
    }

    /// Crée les parcelles qui approchent, et détruit celles qui s'éloignent.
    fn follow_camera(&mut self) {
        let position = self.cameras.main().position / PARCEL_SIZE;
        let center = IVec2::new(position.x.round() as i32, position.z.round() as i32);
        let distance = |place: &IVec2| (*place - center).abs().max_element();

        for (_, parcel) in self.parcels.extract_if(|place, _| distance(place) > FAR) {
            self.scene.world_mut().despawn(parcel.entity);
            // Annule le calcul, s'il attendait encore. Le robot, lui, sert à toutes les parcelles.
            self.assets.meshes.remove(parcel.mesh);
            self.assets.materials.remove(parcel.material);
            self.assets.textures.remove(parcel.texture);
        }

        let around = (-NEAR..=NEAR).flat_map(|z| (-NEAR..=NEAR).map(move |x| center + IVec2::new(x, z)));
        let mut missing: Vec<_> = around.filter(|place| !self.parcels.contains_key(place)).collect();
        // Le thread prend les demandes dans l'ordre : les plus proches d'abord.
        missing.sort_by_key(distance);
        for place in missing {
            let parcel = self.create_parcel(place);
            self.parcels.insert(place, parcel);
        }
    }

    /// Ne calcule rien : les deux fonctions partent dans le thread de chargement.
    fn create_parcel(&mut self, place: IVec2) -> Parcel {
        let center = place.as_vec2() * PARCEL_SIZE;
        let Assets { meshes, textures, materials, .. } = &self.assets;
        let mesh = meshes.declare(move || Ok(Mesh::terrain(PARCEL_SIZE, PARCEL_CELLS, |x, z| height(center.x + x, center.y + z))));
        let texture = textures.declare(move || {
            let world = |pixel: u32| ((pixel as f32 + 0.5) / TEXTURE_SIZE as f32 - 0.5) * PARCEL_SIZE;
            Ok(Texture::from_fn(TEXTURE_SIZE, TEXTURE_SIZE, |x, y| ground_color(center.x + world(x), center.y + world(y))))
        });
        let material = materials.add(Material { roughness: 0.95, ..Material::textured(texture) });
        meshes.request(mesh);
        textures.request(texture);

        let world = self.scene.world_mut();
        let entity = world.spawn((Appearance::new(mesh, material), Transform::from_translation(Vec3::new(center.x, 0.0, center.y)))).id();
        let robot = self.robot.spawn(world);
        let feet = Transform::from_translation(Vec3::Y * height(center.x, center.y)).with_scale(Vec3::splat(2.0));
        world.entity_mut(robot).insert((feet, Spin(1.0), ChildOf(entity)));
        Parcel { entity, mesh, texture, material }
    }
}

impl GameState for EndlessWorld {
    fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
        if frame.input.is_key_pressed(KeyCode::Escape) {
            commands.clear();
        }
        if frame.input.is_key_pressed(KeyCode::Space) {
            self.cameras.main_mut().position.z -= 500.0;
        }
        self.controller.update(&mut self.cameras, &frame.input, frame.elapsed);
        self.follow_camera();
        self.loading.send(self.assets.loading_report());
        Ok(())
    }

    fn update(&mut self, step: Duration, _commands: &mut GameStateCommands) -> Result<(), GameError> {
        self.scene.update(step);
        Ok(())
    }

    fn build_view(&mut self, interpolation: f32, view: &mut SceneView) -> Result<(), GameError> {
        view.cameras = self.cameras.clone();
        view.ambient_light = Vec3::splat(0.35);
        self.scene.build_view(interpolation, view);
        Ok(())
    }
}
