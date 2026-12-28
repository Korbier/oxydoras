//! Le mech de l'exemple 1005, avec l'inspecteur de scène du moteur : `cargo run -p oxydoras-example --example 1014_scene_inspector`
//!
//! - un clic sur une entité de l'arbre montre ses composants ; faire glisser un nombre le change, Ctrl+clic permet de le taper ;
//! - F2 pour ouvrir ou fermer l'inspecteur ;
//! - ZQSD ou les flèches pour se déplacer, page précédente et page suivante pour monter et descendre ;
//! - la souris, bouton droit tenu, pour regarder autour de soi ;
//! - Échap pour quitter.
//!
//! À essayer : cacher `turret`, qui emmène `dome` et `cannon` avec elle, ou agrandir `mech`, dont toutes les pièces suivent. Changer la rotation
//! de `turret`, par contre, ne sert à rien : le système `spin` la fait tourner à chaque pas.
//!
//! Ce qu'il faut écrire :
//! 1. dans les panneaux, un `SceneInspector`, dont les changements partent dans le canal : voir `panels.rs` ;
//! 2. dans `build_view`, `Scene::list_entities`, seulement si l'inspecteur est ouvert ;
//! 3. dans `input`, `Scene::apply` pour chaque changement reçu.
//!
//! Il a besoin de Windows, seul système dont le binding sait créer les surfaces.

// La passe qui dessine la scène est celle de l'exemple 1011.
#[path = "../1011_hdr/lit_scene_pass.rs"]
mod lit_scene_pass;
mod panels;
mod renderer;

use std::time::Duration;

use bevy_ecs::prelude::{Component, Query, Res};
use oxydoras_core::application::Application;
use oxydoras_core::rendering::asset::Assets;
use oxydoras_core::rendering::debug::{CommandReader, command_channel};
use oxydoras_core::application::config::{EngineConfig, WindowConfig};
use oxydoras_core::error::{CoreError, ErrorReport, GameError};
use oxydoras_core::application::game_state::{FrameContext, GameState, GameStateCommands};
use oxydoras_core::glam::{Quat, Vec3};
use oxydoras_core::input::KeyCode;
use oxydoras_core::scene::{Cameras, FreeCameraController, Scene, SceneFile, SceneView, SimulationStep, Transform};
use oxydoras_example::{FREE_CAMERA, QUIT, print_controls};

use crate::lit_scene_pass::Lamp;
use crate::panels::{GuiFocus, LevelCommand};
use crate::renderer::InspectorRenderer;

const LEVEL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/1005_scene_file/mech.toml");

/// Fait tourner une entité autour de son axe vertical, en radians par seconde.
#[derive(Component)]
struct Spin(f32);

fn spin(step: Res<SimulationStep>, mut spinning: Query<(&Spin, &mut Transform)>) {
    for (spin, mut transform) in &mut spinning {
        transform.rotate(Quat::from_rotation_y(spin.0 * step.0.as_secs_f32()));
    }
}

struct Level {
    scene: Scene,
    cameras: Cameras,
    controller: FreeCameraController,
    commands: CommandReader<LevelCommand>,
    gui_focus: GuiFocus,
    inspector_open: bool,
}

impl Level {
    fn new(assets: &Assets, commands: CommandReader<LevelCommand>) -> Result<Self, CoreError> {
        let mut scene = Scene::new();
        scene.add_systems(spin);
        let file = SceneFile::load(LEVEL)?;
        let spawned = file.spawn(scene.world_mut(), assets);
        for (name, speed) in [("patrol", 0.2), ("turret", -0.8)] {
            scene.world_mut().entity_mut(spawned.entity(name)?).insert(Spin(speed));
        }

        let cameras = Cameras::new(file.camera().unwrap_or_default());
        let controller = FreeCameraController::new(cameras.main_id());
        Ok(Self { scene, cameras, controller, commands, gui_focus: GuiFocus::default(), inspector_open: true })
    }
}

impl GameState for Level {
    fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
        for command in self.commands.read() {
            match command {
                LevelCommand::EditScene(edit) => self.scene.apply(edit),
                LevelCommand::SetGuiFocus(focus) => self.gui_focus = focus,
            }
        }

        if frame.input.is_key_pressed(KeyCode::F2) {
            self.inspector_open = !self.inspector_open;
        }
        if frame.input.is_key_pressed(KeyCode::Escape) && !self.gui_focus.keyboard {
            commands.clear();
        }
        if self.gui_focus == GuiFocus::default() {
            self.controller.update(&mut self.cameras, &frame.input, frame.elapsed);
        }
        Ok(())
    }

    fn update(&mut self, step: Duration, _commands: &mut GameStateCommands) -> Result<(), GameError> {
        self.scene.update(step);
        Ok(())
    }

    fn build_view(&mut self, interpolation: f32, view: &mut SceneView) -> Result<(), GameError> {
        view.cameras = self.cameras.clone();
        self.scene.build_view(interpolation, view);
        if self.inspector_open {
            self.scene.list_entities(view);
        }
        Ok(())
    }
}

fn main() -> Result<(), ErrorReport> {
    tracing_subscriber::fmt().init();
    print_controls(&[&[("F2", "ouvrir ou fermer l'inspecteur"), ("Clic sur une entité", "voir ses composants"), ("Glisser un nombre", "le modifier (Ctrl+clic pour le taper)")], FREE_CAMERA, QUIT]);

    let config = EngineConfig {
        window: WindowConfig { title: "Oxydoras : inspecteur de scène".to_string(), width: 1280, height: 720, ..Default::default() },
        ..Default::default()
    };
    // Le jeu remplit `assets`, le `Renderer` vide `updates`. Les panneaux envoient des commandes, l'état les reçoit.
    let (assets, updates) = Assets::new();
    let (sender, receiver) = command_channel();
    let state = Level::new(&assets, receiver)?;

    let lamps = vec![Lamp::new(Vec3::new(3.0, 7.0, 5.0), Vec3::splat(70.0)), Lamp::new(Vec3::new(-6.0, 5.0, -2.0), Vec3::new(20.0, 25.0, 40.0))];
    Application::new(config, Box::new(state), |context| Ok(Box::new(InspectorRenderer::new(context, updates, lamps, sender)?))).run()?;
    Ok(())
}
