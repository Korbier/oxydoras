use std::f32::consts::{FRAC_PI_4, PI, TAU};
use std::time::Duration;

use bevy_ecs::prelude::*;
use oxydoras_core::application::game_state::{FrameContext, GameState, GameStateCommands};
use oxydoras_core::error::GameError;
use oxydoras_core::glam::{Quat, Vec3};
use oxydoras_core::input::KeyCode;
use oxydoras_core::rendering::asset::{Assets, Material};
use oxydoras_core::rendering::mesh::Shape;
use oxydoras_core::scene::{AnimationPlayer, Appearance, Camera, Cameras, FreeCameraController, Light, Model, Scene, SceneView, SimulationStep, SpawnedScene, Transform, WorldTransforms};

const ROBOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/1030_animations/robot.gltf");

const ROBOTS: usize = 5;
/// Du cercle où ils marchent, en mètres.
const RADIUS: f32 = 3.0;
/// La distance que parcourent les pieds en une seconde d'animation. À une autre vitesse, ils glisseraient sur le sol.
const WALKING_SPEED: f32 = 1.45;
/// Une tête ne fait pas un tour complet.
const MAX_HEAD_TURN: f32 = 1.2;
const SPEEDS: [f32; 3] = [1.0, 2.0, 0.25];

/// Au centre du cercle. Il tourne, et porte un robot sur son bord.
#[derive(Component)]
struct Pivot;

/// Sur la racine d'un robot, avec son `AnimationPlayer` : de quoi le retrouver.
#[derive(Component)]
struct Robot;

/// Vers où tourner la tête, calculé par `aim_heads`.
#[derive(Component)]
struct HeadTurn(Quat);

/// Ce que les touches règlent.
#[derive(Resource)]
struct Orders {
    animation: &'static str,
    speed: usize,
    paused: bool,
    follow_camera: bool,
    camera: Vec3,
}

/// Le déplacement vient du jeu, à la vitesse de l'animation : « walk » fait marcher sur place.
fn walk_in_circle(step: Res<SimulationStep>, orders: Res<Orders>, mut pivots: Query<&mut Transform, With<Pivot>>) {
    if orders.paused || orders.animation != "walk" {
        return;
    }
    let angle = WALKING_SPEED / RADIUS * SPEEDS[orders.speed] * step.0.as_secs_f32();
    for mut pivot in &mut pivots {
        pivot.rotate(Quat::from_rotation_y(angle));
    }
}

/// Après un saut, les robots attendent.
fn rest_after_a_jump(mut orders: ResMut<Orders>, mut robots: Query<&mut AnimationPlayer, With<Robot>>) {
    for mut player in &mut robots {
        if player.is_finished() {
            player.play("idle");
            orders.animation = "idle";
        }
    }
}

/// Calcule la rotation de chaque tête, par rapport à son cou. `WorldTransforms` lit tous les `Transform` : c'est au système suivant de les modifier.
fn aim_heads(orders: Res<Orders>, transforms: WorldTransforms, robots: Query<&SpawnedScene, With<Robot>>, mut commands: Commands) {
    for robot in &robots {
        // `SpawnedScene` arrive quand le fichier est lu.
        let (Ok(head), Ok(neck)) = (robot.entity("head"), robot.entity("neck")) else { continue };
        if !orders.follow_camera {
            commands.entity(head).remove::<HeadTurn>();
            continue;
        }
        let Some(world_from_neck) = transforms.world_from_entity(neck) else { continue };
        let target = world_from_neck.inverse().transform_point3(orders.camera);
        // Le visage regarde vers +Z.
        let turn = target.x.atan2(target.z).clamp(-MAX_HEAD_TURN, MAX_HEAD_TURN);
        commands.entity(head).insert(HeadTurn(Quat::from_rotation_y(turn)));
    }
}

/// L'animation a déjà placé la tête, si elle le fait : ce système passe après, et la remplace.
fn turn_heads(mut heads: Query<(&HeadTurn, &mut Transform)>) {
    for (turn, mut transform) in &mut heads {
        transform.rotation = turn.0;
    }
}

pub struct Parade {
    scene: Scene,
    cameras: Cameras,
    controller: FreeCameraController,
}

impl Parade {
    pub fn new(assets: &Assets) -> Self {
        let mut camera = Camera::new(Vec3::new(0.0, 2.6, 7.4));
        camera.look_at(Vec3::Y * 0.8);
        let cameras = Cameras::new(camera);
        let controller = FreeCameraController::new(cameras.main_id());

        let mut scene = Scene::new();
        scene.add_systems((walk_in_circle, rest_after_a_jump, aim_heads, turn_heads).chain());
        let world = scene.world_mut();
        world.insert_resource(Orders { animation: "walk", speed: 0, paused: false, follow_camera: false, camera: camera.position });

        // Un seul modèle, lu une fois. Ses exemplaires partagent les meshes et les clés, mais chacun a son `AnimationPlayer`.
        let model = Model::declare_file(ROBOT, assets);
        for index in 0..ROBOTS {
            let share = index as f32 / ROBOTS as f32;
            let pivot = world.spawn((Pivot, Transform::default().with_rotation(Quat::from_rotation_y(TAU * share)))).id();
            let mut player = AnimationPlayer::new("walk");
            player.seek(share);
            let root = model.spawn(world);
            // Au bord du cercle, tourné dans le sens de la marche.
            let place = Transform::from_translation(Vec3::X * RADIUS).with_rotation(Quat::from_rotation_y(PI));
            world.entity_mut(root).insert((Robot, player, place, ChildOf(pivot)));
        }
        furnish(world, assets);
        Self { scene, cameras, controller }
    }

    /// Donne la même animation à tous les robots.
    fn order(&mut self, animation: &'static str) {
        let world = self.scene.world_mut();
        world.resource_mut::<Orders>().animation = animation;
        let mut robots = world.query_filtered::<&mut AnimationPlayer, With<Robot>>();
        for (index, mut player) in robots.iter_mut(world).enumerate() {
            if animation == "jump" {
                player.play_once(animation); // tous ensemble
            } else if player.name() != animation {
                player.play(animation);
                player.seek(index as f32 * 0.7);
            }
        }
    }

    /// Transmet la vitesse et la pause aux robots.
    fn change(&mut self, change: impl FnOnce(&mut Orders)) {
        let world = self.scene.world_mut();
        let mut orders = world.resource_mut::<Orders>();
        change(&mut orders);
        let (speed, paused) = (SPEEDS[orders.speed], orders.paused);
        for mut player in world.query_filtered::<&mut AnimationPlayer, With<Robot>>().iter_mut(world) {
            (player.speed, player.paused) = (speed, paused);
        }
    }
}

fn furnish(world: &mut World, assets: &Assets) {
    let floor = assets.materials.add(Material { base_color: Vec3::splat(0.25), roughness: 0.8, ..Default::default() });
    world.spawn((Appearance::new(assets.meshes.shape(Shape::Cube), floor), Transform::from_translation(Vec3::Y * -0.1).with_scale(Vec3::new(40.0, 0.2, 40.0))));

    let mut lamp = |position, color, intensity| {
        world.spawn((Light::point(color, intensity, 20.0), Transform::from_translation(position)));
    };
    lamp(Vec3::new(4.0, 4.0, 5.0), Vec3::new(1.0, 0.85, 0.65), 30.0);
    lamp(Vec3::new(-5.0, 3.0, 2.0), Vec3::new(0.5, 0.7, 1.0), 18.0);
    world.spawn((Light::directional(Vec3::ONE, 1.2), Transform::default().with_rotation(Quat::from_rotation_y(0.4) * Quat::from_rotation_x(-FRAC_PI_4))));
}

impl GameState for Parade {
    fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
        if frame.input.is_key_pressed(KeyCode::Escape) {
            commands.clear();
        }
        for (key, animation) in [(KeyCode::Digit1, "walk"), (KeyCode::Digit2, "idle"), (KeyCode::Digit3, "wave"), (KeyCode::Digit4, "jump")] {
            if frame.input.is_key_pressed(key) {
                self.order(animation);
            }
        }
        if frame.input.is_key_pressed(KeyCode::KeyT) {
            self.change(|orders| orders.follow_camera = !orders.follow_camera);
        }
        if frame.input.is_key_pressed(KeyCode::KeyV) {
            self.change(|orders| orders.speed = (orders.speed + 1) % SPEEDS.len());
        }
        if frame.input.is_key_pressed(KeyCode::KeyP) {
            self.change(|orders| orders.paused = !orders.paused);
        }
        self.controller.update(&mut self.cameras, &frame.input, frame.elapsed);
        self.scene.world_mut().resource_mut::<Orders>().camera = self.cameras.main().position;
        Ok(())
    }

    fn update(&mut self, step: Duration, _commands: &mut GameStateCommands) -> Result<(), GameError> {
        self.scene.update(step);
        Ok(())
    }

    fn build_view(&mut self, interpolation: f32, view: &mut SceneView) -> Result<(), GameError> {
        view.cameras = self.cameras.clone();
        view.ambient_light = Vec3::splat(0.2);
        self.scene.build_view(interpolation, view);
        Ok(())
    }
}
