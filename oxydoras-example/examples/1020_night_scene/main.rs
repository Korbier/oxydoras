//! Une rue la nuit, décrite dans un fichier, `night.toml` : `cargo run -p oxydoras-example --example 1020_night_scene`
//!
//! - R pour relire le fichier, sans relancer le programme : change une lumière, enregistre, et appuie ;
//! - un clic sur une entité de l'arbre montre ses composants : la couleur, l'intensité, la portée et le cône d'une lumière se règlent là ;
//! - F2 pour ouvrir ou fermer l'inspecteur ;
//! - ZQSD ou les flèches pour se déplacer, page précédente et page suivante pour monter et descendre ;
//! - la souris, bouton droit tenu, pour regarder autour de soi ;
//! - Échap pour quitter.
//!
//! À essayer : dans l'inspecteur, choisir `headlight` et ouvrir son cône, ou décocher « visible » sur `left_lamp`, dont l'ampoule s'éteint avec le
//! mât. L'inspecteur n'enregistre rien : quand un réglage te plaît, recopie-le dans le fichier, avec les mêmes unités.
//!
//! Le code ne parle d'aucune lumière : elles viennent toutes du fichier. Il en reprend seulement la lumière ambiante, dans `build_view`.
//!
//! Il a besoin de Windows, seul système dont le binding sait créer les surfaces.

// La passe éclairée est celle de l'exemple 1019, et les panneaux ceux de l'exemple 1014.
#[path = "../1019_lights/light_pass.rs"]
mod light_pass;
#[path = "../1014_scene_inspector/panels.rs"]
mod panels;
mod renderer;

use std::time::Duration;

use bevy_ecs::prelude::{Component, Query, Res};
use oxydoras_core::application::Application;
use oxydoras_core::application::config::{EngineConfig, WindowConfig};
use oxydoras_core::application::game_state::{FrameContext, GameState, GameStateCommands};
use oxydoras_core::error::{CoreError, ErrorReport, GameError};
use oxydoras_core::glam::{Quat, Vec3};
use oxydoras_core::input::KeyCode;
use oxydoras_core::rendering::asset::Assets;
use oxydoras_core::rendering::debug::{CommandReader, command_channel};
use oxydoras_core::scene::{Cameras, FreeCameraController, Scene, SceneFile, SceneView, SimulationStep, SpawnedScene, Transform};
use oxydoras_example::{FREE_CAMERA, QUIT, print_controls};

use crate::panels::{GuiFocus, LevelCommand};
use crate::renderer::NightRenderer;

const LEVEL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/1020_night_scene/night.toml");

/// Fait tourner une entité autour de son axe vertical, en radians par seconde. Ses enfants tournent avec elle.
#[derive(Component)]
struct Spin(f32);

fn spin(step: Res<SimulationStep>, mut spinning: Query<(&Spin, &mut Transform)>) {
    for (spin, mut transform) in &mut spinning {
        transform.rotate(Quat::from_rotation_y(spin.0 * step.0.as_secs_f32()));
    }
}

struct Street {
    scene: Scene,
    assets: Assets,
    spawned: SpawnedScene,
    ambient_light: Vec3,
    cameras: Cameras,
    controller: FreeCameraController,
    commands: CommandReader<LevelCommand>,
    gui_focus: GuiFocus,
    inspector_open: bool,
}

impl Street {
    fn new(assets: Assets, commands: CommandReader<LevelCommand>) -> Result<Self, CoreError> {
        let mut scene = Scene::new();
        scene.add_systems(spin);

        let file = SceneFile::load(LEVEL)?;
        let spawned = spawn(&file, &mut scene, &assets)?;
        let cameras = Cameras::new(file.camera().unwrap_or_default());
        let controller = FreeCameraController::new(cameras.main_id());
        Ok(Self {
            scene,
            assets,
            spawned,
            ambient_light: file.ambient_light(),
            cameras,
            controller,
            commands,
            gui_focus: GuiFocus::default(),
            inspector_open: true,
        })
    }

    /// La caméra reste où le joueur l'a mise.
    fn reload(&mut self) -> Result<(), CoreError> {
        let file = SceneFile::load(LEVEL)?;
        let spawned = spawn(&file, &mut self.scene, &self.assets)?;
        // L'ancien niveau ne part que si le nouveau est prêt.
        let old = std::mem::replace(&mut self.spawned, spawned);
        self.scene.world_mut().despawn(old.root());
        self.ambient_light = file.ambient_light();
        Ok(())
    }
}

/// Crée les entités du fichier, puis fait tourner celle qui porte le robot.
fn spawn(file: &SceneFile, scene: &mut Scene, assets: &Assets) -> Result<SpawnedScene, CoreError> {
    let world = scene.world_mut();
    let spawned = file.spawn(world, assets);
    match spawned.entity("patrol") {
        Ok(patrol) => _ = world.entity_mut(patrol).insert(Spin(0.4)),
        Err(error) => {
            world.despawn(spawned.root()); // ne pas laisser un niveau incomplet
            return Err(error);
        }
    }
    Ok(spawned)
}

impl GameState for Street {
    fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
        for command in self.commands.read() {
            match command {
                LevelCommand::EditScene(edit) => self.scene.apply(edit),
                LevelCommand::SetGuiFocus(focus) => self.gui_focus = focus,
            }
        }

        if !self.gui_focus.keyboard {
            if frame.input.is_key_pressed(KeyCode::Escape) {
                commands.clear();
            }
            if frame.input.is_key_pressed(KeyCode::KeyR) {
                // Une faute dans le fichier ne ferme pas le jeu : le message dit quoi corriger, et l'ancienne scène reste là.
                match self.reload() {
                    Ok(()) => println!("Scène relue."),
                    Err(error) => eprintln!("{}", ErrorReport::from(error)),
                }
            }
        }
        if frame.input.is_key_pressed(KeyCode::F2) {
            self.inspector_open = !self.inspector_open;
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
        view.ambient_light = self.ambient_light;
        self.scene.build_view(interpolation, view);
        if self.inspector_open {
            self.scene.list_entities(view);
        }
        Ok(())
    }
}

fn main() -> Result<(), ErrorReport> {
    tracing_subscriber::fmt().init();
    let editing = &[("R", "relire night.toml, après l'avoir modifié et enregistré"), ("F2", "ouvrir ou fermer l'inspecteur"), ("Clic sur une entité", "voir ses composants"), ("Glisser un nombre", "le modifier (Ctrl+clic pour le taper)")];
    print_controls(&[editing, FREE_CAMERA, QUIT]);

    let config = EngineConfig {
        window: WindowConfig { title: "Oxydoras : une rue la nuit".to_string(), width: 1280, height: 720, ..Default::default() },
        ..Default::default()
    };
    // Le jeu remplit `assets`, le `Renderer` vide `updates`. Les panneaux envoient des commandes, l'état les reçoit.
    let (assets, updates) = Assets::new();
    let (sender, receiver) = command_channel();
    Application::new(config, Box::new(Street::new(assets, receiver)?), |context| Ok(Box::new(NightRenderer::new(context, updates, sender)?))).run()?;
    Ok(())
}
