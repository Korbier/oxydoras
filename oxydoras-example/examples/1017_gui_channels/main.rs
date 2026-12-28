//! Une balle qui rebondit, et un panneau qui parle avec le jeu dans les deux sens : `cargo run -p oxydoras-example --example 1017_gui_channels`
//!
//! - le bouton « Lancer la balle » la relance, le curseur change son élasticité ;
//! - la console montre chaque échange : `jeu -> interface`, `interface -> jeu`, puis `reçu par le jeu` ;
//! - Échap pour quitter.
//!
//! Le jeu et les panneaux ne se connaissent pas. Deux canaux du moteur les relient :
//! - `value_channel` : le jeu envoie son état à chaque pas, et les panneaux affichent le dernier reçu ;
//! - `command_channel` : les panneaux envoient des commandes, et le jeu les lit toutes, dans l'ordre.
//!
//! Ce qu'il faut écrire :
//! 1. le type de la valeur, et l'enum des commandes, avec `#[derive(Debug)]` pour les traces : voir `panels.rs` ;
//! 2. dans `main`, les deux canaux, et un filtre qui laisse passer les traces de `gui` ;
//! 3. dans l'état, `read` au début de `input`, et `send` à la fin de `update`.
//!
//! Il a besoin de Windows, seul système dont le binding sait créer les surfaces.

// La passe qui dessine la scène est celle de l'exemple 1011.
#[path = "../1011_hdr/lit_scene_pass.rs"]
mod lit_scene_pass;
mod panels;
mod renderer;

use std::time::Duration;

use bevy_ecs::prelude::{Component, Query, Res, ResMut, Resource};
use oxydoras_core::application::Application;
use oxydoras_core::application::config::{EngineConfig, WindowConfig};
use oxydoras_core::application::game_state::{FrameContext, GameState, GameStateCommands};
use oxydoras_core::error::{ErrorReport, GameError};
use oxydoras_core::glam::Vec3;
use oxydoras_core::input::KeyCode;
use oxydoras_core::rendering::asset::Assets;
use oxydoras_core::rendering::debug::{CommandReader, ValueSender, command_channel, value_channel};
use oxydoras_core::rendering::mesh::Shape;
use oxydoras_core::scene::{Appearance, Camera, Cameras, Scene, SceneView, SimulationStep, Transform};
use oxydoras_example::{QUIT, print_controls};
use tracing_subscriber::filter::{LevelFilter, Targets};
use tracing_subscriber::prelude::*;

use crate::lit_scene_pass::Lamp;
use crate::panels::{BallCommand, BallStatus};
use crate::renderer::BallRenderer;

const GRAVITY: f32 = 9.81;
const THROW_SPEED: f32 = 8.0;
const BALL_RADIUS: f32 = 0.5;
/// En dessous, la balle reste au sol. Sinon, elle ferait des rebonds minuscules sans jamais s'arrêter.
const MIN_BOUNCE_SPEED: f32 = 0.5;
const START_STATUS: BallStatus = BallStatus { bounces: 0, bounciness: 0.8 };

/// La vitesse verticale de la balle.
#[derive(Component)]
struct Ball(f32);

/// La même valeur que celle des panneaux.
#[derive(Resource)]
struct Status(BallStatus);

fn bounce(step: Res<SimulationStep>, mut status: ResMut<Status>, mut balls: Query<(&mut Ball, &mut Transform)>) {
    for (mut ball, mut transform) in &mut balls {
        ball.0 -= GRAVITY * step.0.as_secs_f32();
        transform.translation.y += ball.0 * step.0.as_secs_f32();
        if transform.translation.y < BALL_RADIUS {
            transform.translation.y = BALL_RADIUS;
            ball.0 *= -status.0.bounciness;
            if ball.0 > MIN_BOUNCE_SPEED {
                status.0.bounces += 1;
            } else {
                ball.0 = 0.0;
            }
        }
    }
}

struct Level {
    scene: Scene,
    cameras: Cameras,
    status: ValueSender<BallStatus>,
    commands: CommandReader<BallCommand>,
}

impl Level {
    fn new(assets: &Assets, status: ValueSender<BallStatus>, commands: CommandReader<BallCommand>) -> Self {
        let mut scene = Scene::new();
        scene.add_systems(bounce);
        scene.world_mut().insert_resource(Status(START_STATUS));

        let ground = Appearance::new(assets.meshes.shape(Shape::Cube), assets.materials.color(Vec3::new(0.25, 0.25, 0.27)));
        scene.world_mut().spawn((ground, Transform::from_translation(Vec3::new(0.0, -0.1, 0.0)).with_scale(Vec3::new(12.0, 0.2, 8.0))));
        let ball = Appearance::new(assets.meshes.shape(Shape::Sphere), assets.materials.color(Vec3::new(0.9, 0.45, 0.05)));
        scene.world_mut().spawn((ball, Ball(THROW_SPEED), Transform::from_translation(Vec3::Y * BALL_RADIUS).with_scale(Vec3::splat(2.0 * BALL_RADIUS))));

        let mut camera = Camera::new(Vec3::new(0.0, 3.0, 9.0));
        camera.look_at(Vec3::new(0.0, 1.8, 0.0));
        Self { scene, cameras: Cameras::new(camera), status, commands }
    }

    fn throw_ball(&mut self) {
        let world = self.scene.world_mut();
        for mut ball in world.query::<&mut Ball>().iter_mut(world) {
            ball.0 = THROW_SPEED;
        }
        world.resource_mut::<Status>().0.bounces = 0;
    }
}

impl GameState for Level {
    fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
        // Une liste, pour que `throw_ball` puisse emprunter tout l'état.
        for command in self.commands.read().collect::<Vec<_>>() {
            match command {
                BallCommand::Throw => self.throw_ball(),
                BallCommand::SetBounciness(bounciness) => self.scene.world_mut().resource_mut::<Status>().0.bounciness = bounciness,
            }
        }

        if frame.input.is_key_pressed(KeyCode::Escape) {
            commands.clear();
        }
        Ok(())
    }

    fn update(&mut self, step: Duration, _commands: &mut GameStateCommands) -> Result<(), GameError> {
        self.scene.update(step);
        // À chaque pas, sans se demander si quelque chose a changé : les traces, elles, ne gardent que les changements.
        self.status.send(self.scene.world().resource::<Status>().0);
        Ok(())
    }

    fn build_view(&mut self, interpolation: f32, view: &mut SceneView) -> Result<(), GameError> {
        view.cameras = self.cameras.clone();
        self.scene.build_view(interpolation, view);
        Ok(())
    }
}

fn main() -> Result<(), ErrorReport> {
    // Les échanges sont au niveau `debug`, sous le nom `gui`. Pour le reste, `info` suffit.
    let filter = Targets::new().with_default(LevelFilter::INFO).with_target("gui", LevelFilter::DEBUG);
    tracing_subscriber::registry().with(tracing_subscriber::fmt::layer()).with(filter).init();
    print_controls(&[&[("Bouton « Lancer la balle »", "relancer la balle"), ("Curseur « élasticité »", "changer la hauteur des rebonds")], QUIT]);

    let config = EngineConfig {
        window: WindowConfig {
            title: "Oxydoras : échanges entre le jeu et l'interface".to_string(),
            width: 1280,
            height: 720,
            ..Default::default()
        },
        ..Default::default()
    };
    // Le jeu remplit `assets`, le `Renderer` vide `updates`.
    let (assets, updates) = Assets::new();
    // Du jeu vers les panneaux, puis des panneaux vers le jeu.
    let (status_sender, status_reader) = value_channel(START_STATUS);
    let (command_sender, command_reader) = command_channel();
    let state = Level::new(&assets, status_sender, command_reader);

    let lamps = vec![Lamp::new(Vec3::new(3.0, 6.0, 4.0), Vec3::splat(60.0)), Lamp::new(Vec3::new(-5.0, 4.0, 1.0), Vec3::new(15.0, 20.0, 35.0))];
    Application::new(config, Box::new(state), |context| Ok(Box::new(BallRenderer::new(context, updates, lamps, status_reader, command_sender)?))).run()?;
    Ok(())
}
