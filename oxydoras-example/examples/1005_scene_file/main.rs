//! Un mech décrit dans un fichier, `mech.toml` : `cargo run -p oxydoras-example --example 1005_scene_file`
//!
//! - R pour relire le fichier, sans relancer le programme : change une couleur ou une place, enregistre, et appuie ;
//! - ZQSD ou les flèches pour se déplacer, page précédente et page suivante pour monter et descendre ;
//! - la souris, bouton droit tenu, pour regarder autour de soi ;
//! - F1 pour ouvrir ou fermer la fenêtre des mesures de temps ;
//! - Échap pour quitter.
//!
//! Le partage du travail : le fichier dit ce qu'il y a et où, le jeu dit ce qui bouge. Le jeu retrouve par leur nom les entités à animer.
//!
//! Il a besoin de Windows, seul système dont le binding sait créer les surfaces.

mod renderer;

use std::time::Duration;

use bevy_ecs::prelude::*;
use oxydoras_core::application::Application;
use oxydoras_core::rendering::asset::Assets;
use oxydoras_core::application::config::{EngineConfig, WindowConfig};
use oxydoras_core::error::{CoreError, ErrorReport, GameError};
use oxydoras_core::application::game_state::{FrameContext, GameState, GameStateCommands};
use oxydoras_core::glam::Quat;
use oxydoras_core::input::KeyCode;
use oxydoras_core::rendering::debug::StatsOverlay;
use oxydoras_core::scene::{Cameras, FreeCameraController, Scene, SceneFile, SceneView, SimulationStep, SpawnedScene, Transform};
use oxydoras_example::{FREE_CAMERA, QUIT, STATS, print_controls};

use crate::renderer::ObjectsRenderer;

const LEVEL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/1005_scene_file/mech.toml");

/// Fait tourner une entité autour de son axe vertical, en radians par seconde. Ses enfants tournent avec elle.
#[derive(Component)]
struct Spin(f32);

fn spin(step: Res<SimulationStep>, mut spinning: Query<(&Spin, &mut Transform)>) {
    for (spin, mut transform) in &mut spinning {
        transform.rotate(Quat::from_rotation_y(spin.0 * step.0.as_secs_f32()));
    }
}

struct Level {
    scene: Scene,
    assets: Assets,
    spawned: SpawnedScene,
    cameras: Cameras,
    controller: FreeCameraController,
}

impl Level {
    fn new(assets: Assets) -> Result<Self, CoreError> {
        let mut scene = Scene::new();
        scene.add_systems(spin);

        let file = SceneFile::load(LEVEL)?;
        let spawned = spawn(&file, &mut scene, &assets)?;
        let cameras = Cameras::new(file.camera().unwrap_or_default());
        let controller = FreeCameraController::new(cameras.main_id());
        Ok(Self { scene, assets, spawned, cameras, controller })
    }

    /// La caméra reste où le joueur l'a mise.
    fn reload(&mut self) -> Result<(), CoreError> {
        let spawned = spawn(&SceneFile::load(LEVEL)?, &mut self.scene, &self.assets)?;
        // L'ancien niveau ne part que si le nouveau est prêt.
        let old = std::mem::replace(&mut self.spawned, spawned);
        self.scene.world_mut().despawn(old.root());
        Ok(())
    }
}

/// Crée les entités du fichier, puis ajoute à certaines le composant du jeu qui les fait tourner.
fn spawn(file: &SceneFile, scene: &mut Scene, assets: &Assets) -> Result<SpawnedScene, CoreError> {
    let world = scene.world_mut();
    let spawned = file.spawn(world, assets);
    for (name, speed) in [("patrol", 0.5), ("turret", -1.2)] {
        match spawned.entity(name) {
            Ok(entity) => _ = world.entity_mut(entity).insert(Spin(speed)),
            Err(error) => {
                world.despawn(spawned.root()); // ne pas laisser un niveau incomplet
                return Err(error);
            }
        }
    }
    Ok(spawned)
}

impl GameState for Level {
    fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
        if frame.input.is_key_pressed(KeyCode::Escape) {
            commands.clear();
        }
        if frame.input.is_key_pressed(KeyCode::KeyR) {
            // Une faute dans le fichier ne ferme pas le jeu : le message dit quoi corriger, et l'ancien niveau reste là.
            match self.reload() {
                Ok(()) => println!("Scène relue."),
                Err(error) => eprintln!("{}", ErrorReport::from(error)),
            }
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
        self.scene.build_view(interpolation, view);
        Ok(())
    }
}

fn main() -> Result<(), ErrorReport> {
    tracing_subscriber::fmt().init();
    print_controls(&[&[("R", "relire mech.toml, après l'avoir modifié et enregistré")], FREE_CAMERA, STATS, QUIT]);

    let config = EngineConfig {
        window: WindowConfig { title: "Oxydoras : scène dans un fichier".to_string(), width: 1280, height: 720, ..Default::default() },
        ..Default::default()
    };
    let (assets, updates) = Assets::new();
    // Le `Renderer` n'a pas de render graph : `StatsOverlay` le mesure, et ajoute la fenêtre que F1 ouvre.
    Application::new(config, Box::new(Level::new(assets)?), |context| Ok(Box::new(StatsOverlay::new(context, ObjectsRenderer::new(context, updates)?)?))).run()?;
    Ok(())
}
