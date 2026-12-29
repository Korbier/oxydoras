use std::f32::consts::{FRAC_PI_3, TAU};
use std::time::Duration;

use bevy_ecs::prelude::*;
use oxydoras_core::application::game_state::{FrameContext, GameState, GameStateCommands};
use oxydoras_core::error::GameError;
use oxydoras_core::glam::{Quat, Vec3};
use oxydoras_core::input::{InputView, KeyCode};
use oxydoras_core::rendering::asset::Assets;
use oxydoras_core::rendering::debug::ValueSender;
use oxydoras_core::rendering::mesh::Shape;
use oxydoras_core::scene::{Appearance, Camera, Cameras, Light, Scene, SceneView, SimulationStep, Transform};

/// Le côté du sol, en mètres.
const GROUND_SIZE: f32 = 16.0;
/// En mètres par seconde.
const PLAYER_SPEED: f32 = 6.0;
const BALL_COUNT: u32 = 8;
/// En dessous de cette distance, le joueur ramasse la boule. En mètres.
const REACH: f32 = 0.9;

/// Ce que le panneau affiche.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Hud {
    pub collected: u32,
    pub total: u32,
}

/// La partie en cours.
pub struct Game {
    scene: Scene,
    assets: Assets,
    hud: ValueSender<Hud>,
}

impl Game {
    pub fn new(assets: Assets, hud: ValueSender<Hud>) -> Self {
        let mut scene = Scene::new();
        spawn_decor(scene.world_mut(), &assets);

        spawn_player(scene.world_mut(), &assets);
        scene.world_mut().insert_resource(Direction(Vec3::ZERO));
        scene.add_systems(walk);

        spawn_balls(scene.world_mut(), &assets);
        scene.world_mut().insert_resource(Collected(0));
        scene.add_systems(collect.after(walk));

        Self { scene, assets, hud }
    }
}

/// Un sol et un soleil.
fn spawn_decor(world: &mut World, assets: &Assets) {
    let ground = Appearance::new(assets.meshes.shape(Shape::Cube), assets.materials.color(Vec3::new(0.12, 0.2, 0.12)));
    world.spawn((ground, Transform::from_translation(Vec3::Y * -0.1).with_scale(Vec3::new(GROUND_SIZE, 0.2, GROUND_SIZE))));

    // Sans rotation, une lumière éclaire vers -Z. Celle-ci est penchée vers le sol.
    world.spawn((Light::directional(Vec3::ONE, 2.5), Transform::default().with_rotation(Quat::from_rotation_y(0.5) * Quat::from_rotation_x(-FRAC_PI_3))));
}

/// Marque l'entité que le joueur dirige.
#[derive(Component)]
struct Player;

/// Ce que le joueur demande au clavier. De longueur 1, ou nulle à l'arrêt.
#[derive(Resource)]
struct Direction(Vec3);

fn spawn_player(world: &mut World, assets: &Assets) {
    let player = Appearance::new(assets.meshes.shape(Shape::Cube), assets.materials.color(Vec3::new(0.05, 0.25, 0.9)));
    // Un cube d'un mètre a son centre à 0,5 m du sol.
    world.spawn((Player, player, Transform::from_translation(Vec3::Y * 0.5)));
}

/// Fait avancer le joueur, sans le laisser sortir du sol.
fn walk(step: Res<SimulationStep>, direction: Res<Direction>, mut players: Query<&mut Transform, With<Player>>) {
    let limit = GROUND_SIZE / 2.0 - 0.5;
    for mut transform in &mut players {
        let position = transform.translation + direction.0 * PLAYER_SPEED * step.0.as_secs_f32();
        transform.translation = position.clamp(Vec3::new(-limit, position.y, -limit), Vec3::new(limit, position.y, limit));
    }
}

/// La direction demandée au clavier, vue par la caméra : vers le haut de l'écran, c'est vers -Z.
fn read_direction(input: &InputView) -> Vec3 {
    let is_down = |keys: [KeyCode; 2]| f32::from(u8::from(keys.into_iter().any(|key| input.is_key_down(key))));
    // Les noms sont ceux d'un clavier QWERTY : ces touches sont ZQSD sur un AZERTY.
    let x = is_down([KeyCode::KeyD, KeyCode::ArrowRight]) - is_down([KeyCode::KeyA, KeyCode::ArrowLeft]);
    let z = is_down([KeyCode::KeyS, KeyCode::ArrowDown]) - is_down([KeyCode::KeyW, KeyCode::ArrowUp]);
    Vec3::new(x, 0.0, z).normalize_or_zero()
}

/// Marque une boule à ramasser.
#[derive(Component)]
struct Ball;

/// Le nombre de boules ramassées.
#[derive(Resource)]
struct Collected(u32);

fn spawn_balls(world: &mut World, assets: &Assets) {
    let ball = Appearance::new(assets.meshes.shape(Shape::Sphere), assets.materials.color(Vec3::new(1.0, 0.6, 0.05)));
    for index in 0..BALL_COUNT {
        // En cercle autour du joueur, une sur deux plus loin.
        let angle = index as f32 / BALL_COUNT as f32 * TAU;
        let distance = if index % 2 == 0 { 3.5 } else { 6.0 };
        let position = Quat::from_rotation_y(angle) * Vec3::X * distance + Vec3::Y * 0.4;
        world.spawn((Ball, ball, Transform::from_translation(position).with_scale(Vec3::splat(0.6))));
    }
}

/// Enlève les boules que le joueur touche, et les compte.
fn collect(mut commands: Commands, mut collected: ResMut<Collected>, players: Query<&Transform, With<Player>>, balls: Query<(Entity, &Transform), With<Ball>>) {
    for player in &players {
        for (entity, ball) in &balls {
            if player.translation.distance(ball.translation) < REACH {
                commands.entity(entity).despawn();
                collected.0 += 1;
            }
        }
    }
}

impl GameState for Game {
    /// Une fois par image : retenir ce que le joueur demande.
    fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
        if frame.input.is_key_pressed(KeyCode::Escape) {
            commands.clear(); // plus aucun état : le jeu s'arrête
        }
        self.scene.world_mut().resource_mut::<Direction>().0 = read_direction(&frame.input);
        Ok(())
    }

    /// Soixante fois par seconde, quel que soit l'écran : faire avancer le jeu.
    fn update(&mut self, step: Duration, commands: &mut GameStateCommands) -> Result<(), GameError> {
        self.scene.update(step);

        let collected = self.scene.world().resource::<Collected>().0;
        self.hud.send(Hud { collected, total: BALL_COUNT });
        if collected == BALL_COUNT {
            commands.push(Box::new(Victory { assets: self.assets.clone(), hud: self.hud.clone() }));
        }
        Ok(())
    }

    /// Une fois par image : montrer la scène au rendu.
    fn build_view(&mut self, interpolation: f32, view: &mut SceneView) -> Result<(), GameError> {
        let mut camera = Camera::new(Vec3::new(0.0, 13.0, 11.0));
        camera.look_at(Vec3::ZERO);
        view.cameras = Cameras::new(camera);
        view.ambient_light = Vec3::splat(0.15);
        self.scene.build_view(interpolation, view);
        Ok(())
    }
}

/// Toutes les boules sont ramassées. Posé sur la partie, qui reste visible mais n'avance plus.
struct Victory {
    assets: Assets,
    hud: ValueSender<Hud>,
}

impl GameState for Victory {
    fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
        if frame.input.is_key_pressed(KeyCode::Enter) {
            commands.clear();
            commands.push(Box::new(Game::new(self.assets.clone(), self.hud.clone())));
        }
        if frame.input.is_key_pressed(KeyCode::Escape) {
            commands.clear();
        }
        Ok(())
    }
}
