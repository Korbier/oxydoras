//! Une foule de boules, et un panneau qui montre où passe le temps d'une image :
//! `cargo run --release -p oxydoras-example --example 1013_stats`
//!
//! - le curseur « boules » change leur nombre : regarder quelles mesures augmentent ;
//! - ZQSD ou les flèches pour se déplacer, page précédente et page suivante pour monter et descendre ;
//! - la souris, bouton droit tenu, pour regarder autour de soi ;
//! - F1 pour ouvrir ou fermer la fenêtre des mesures de temps ;
//! - Échap pour quitter.
//!
//! Le moteur mesure déjà ses étapes sur le CPU, et chaque passe du render graph sur le CPU et le GPU. `StatsPanel`, fourni par le moteur,
//! affiche le tout, et F1 l'ouvre dans tous les exemples de core qui ont une fenêtre. Il reste à écrire :
//! 1. dans les panneaux, un `StatsPanel`, dont `show` est appelée à chaque frame ;
//! 2. pour mesurer son propre code, un `StatService` partagé avec `Application`, et un `scoped_timer`. Ici, `simulation::vague`.
//!
//! Avec `--release`, comme pour toute mesure : sans optimisation, le CPU est bien plus lent.
//!
//! Il a besoin de Windows, seul système dont le binding sait créer les surfaces.

mod lit_scene_pass;
mod panels;
mod renderer;

use std::time::Duration;

use bevy_ecs::prelude::{Component, Entity, Query, Res};
use oxydoras_core::application::Application;
use oxydoras_core::rendering::asset::{Assets, Handle, Material};
use oxydoras_core::rendering::debug::{CommandReader, command_channel};
use oxydoras_core::application::config::{EngineConfig, WindowConfig};
use oxydoras_core::error::{ErrorReport, GameError};
use oxydoras_core::application::game_state::{FrameContext, GameState, GameStateCommands};
use oxydoras_core::glam::Vec3;
use oxydoras_core::input::KeyCode;
use oxydoras_core::rendering::mesh::{Mesh, Shape};
use oxydoras_core::scene::{Appearance, Camera, Cameras, FreeCameraController, Scene, SceneView, SimulationStep, Transform};
use oxydoras_core::application::stats::StatService;
use oxydoras_example::{FREE_CAMERA, QUIT, STATS, print_controls};

use crate::lit_scene_pass::Lamp;
use crate::panels::CrowdCommand;
use crate::renderer::StatsRenderer;

/// Les boules forment des rangées de cette longueur.
const ROW_LENGTH: usize = 100;
const START_COUNT: usize = 2_000;

/// Fait monter et descendre une boule.
#[derive(Component)]
struct Wave {
    /// En radians.
    phase: f32,
}

fn move_balls(step: Res<SimulationStep>, mut balls: Query<(&mut Wave, &mut Transform)>) {
    for (mut wave, mut transform) in &mut balls {
        wave.phase += step.0.as_secs_f32() * 2.0;
        transform.translation.y = 0.5 + 0.4 * wave.phase.sin();
    }
}

struct Crowd {
    scene: Scene,
    balls: Vec<Entity>,
    ball_mesh: Handle<Mesh>,
    ball_materials: [Handle<Material>; 3],

    cameras: Cameras,
    controller: FreeCameraController,
    commands: CommandReader<CrowdCommand>,
    mouse_on_panel: bool,
    /// Le même que celui du moteur.
    stats: StatService,
}

impl Crowd {
    fn new(assets: &Assets, commands: CommandReader<CrowdCommand>, stats: StatService) -> Self {
        let mut scene = Scene::new();
        scene.add_systems(move_balls);
        let ground = Appearance::new(assets.meshes.shape(Shape::Cube), assets.materials.color(Vec3::new(0.25, 0.25, 0.27)));
        scene.world_mut().spawn((ground, Transform::from_translation(Vec3::new(0.0, -0.1, -60.0)).with_scale(Vec3::new(80.0, 0.2, 160.0))));

        let mut camera = Camera::new(Vec3::new(0.0, 9.0, 16.0));
        camera.look_at(Vec3::new(0.0, 0.0, -8.0));
        let cameras = Cameras::new(camera);
        let colors = [Vec3::new(0.8, 0.08, 0.05), Vec3::new(0.9, 0.45, 0.05), Vec3::new(0.08, 0.25, 0.8)];

        let mut crowd = Self {
            scene,
            balls: Vec::new(),
            ball_mesh: assets.meshes.shape(Shape::Sphere),
            ball_materials: colors.map(|color| assets.materials.color(color)),
            controller: FreeCameraController::new(cameras.main_id()),
            cameras,
            commands,
            mouse_on_panel: false,
            stats,
        };
        crowd.set_ball_count(START_COUNT);
        crowd
    }

    fn set_ball_count(&mut self, count: usize) {
        for ball in self.balls.drain(count.min(self.balls.len())..) {
            self.scene.world_mut().despawn(ball);
        }
        for index in self.balls.len()..count {
            let (row, column) = (index / ROW_LENGTH, index % ROW_LENGTH);
            let position = Vec3::new(column as f32 * 0.7 - 34.65, 0.5, 6.0 - row as f32 * 0.7);
            let appearance = Appearance::new(self.ball_mesh, self.ball_materials[index % self.ball_materials.len()]);
            let wave = Wave { phase: column as f32 * 0.2 + row as f32 * 0.3 };
            let ball = self.scene.world_mut().spawn((appearance, wave, Transform::from_translation(position).with_scale(Vec3::splat(0.5))));
            self.balls.push(ball.id());
        }
    }
}

impl GameState for Crowd {
    fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
        // Un curseur qu'on déplace envoie beaucoup de nombres : seul le dernier compte.
        let mut ball_count = None;
        for command in self.commands.read() {
            match command {
                CrowdCommand::SetBallCount(count) => ball_count = Some(count),
                CrowdCommand::SetMouseOnPanel(mouse_on_panel) => self.mouse_on_panel = mouse_on_panel,
            }
        }
        if let Some(count) = ball_count {
            self.set_ball_count(count);
        }

        if frame.input.is_key_pressed(KeyCode::Escape) {
            commands.clear();
        }
        if !self.mouse_on_panel {
            self.controller.update(&mut self.cameras, &frame.input, frame.elapsed);
        }
        Ok(())
    }

    fn update(&mut self, step: Duration, _commands: &mut GameStateCommands) -> Result<(), GameError> {
        // Mesuré jusqu'à la fin de la fonction, et affiché sous `simulation`.
        let _timer = self.stats.scoped_timer("simulation::vague");
        self.scene.update(step);
        Ok(())
    }

    fn build_view(&mut self, interpolation: f32, view: &mut SceneView) -> Result<(), GameError> {
        view.cameras = self.cameras.clone();
        self.scene.build_view(interpolation, view);
        Ok(())
    }
}

fn main() -> Result<(), ErrorReport> {
    tracing_subscriber::fmt().init();
    print_controls(&[&[("Curseur « boules »", "changer le nombre de boules")], FREE_CAMERA, STATS, QUIT]);

    let config = EngineConfig {
        window: WindowConfig { title: "Oxydoras : mesures de temps".to_string(), width: 1280, height: 720, ..Default::default() },
        ..Default::default()
    };
    // Le jeu remplit `assets`, le `Renderer` vide `updates`. Les panneaux envoient des commandes, l'état les reçoit.
    let (assets, updates) = Assets::new();
    let (sender, receiver) = command_channel();
    // Une copie désigne le même service : le jeu et le moteur y mettent leurs mesures.
    let stats = StatService::default();
    let state = Crowd::new(&assets, receiver, stats.clone());

    let lamps = [-18.0, 0.0, 18.0].map(|x| Lamp::new(Vec3::new(x, 8.0, 0.0), Vec3::splat(60.0))).to_vec();
    Application::new(config, Box::new(state), |context| Ok(Box::new(StatsRenderer::new(context, updates, lamps, sender)?))).with_stat_service(stats).run()?;
    Ok(())
}
