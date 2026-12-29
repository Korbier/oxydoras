//! Les trois sortes de lumières, sur des boules de plus en plus rugueuses : `cargo run -p oxydoras-example --example 1019_lights`
//!
//! - le panneau « Lumières » allume, éteint et règle chaque lumière ;
//! - ZQSD ou les flèches pour se déplacer, page précédente et page suivante pour monter et descendre ;
//! - la souris, bouton droit tenu, pour regarder autour de soi ;
//! - F1 pour ouvrir ou fermer la fenêtre des mesures de temps ;
//! - Échap pour quitter.
//!
//! De gauche à droite, la rugosité va de 0 à 1 : le reflet s'étale et s'affaiblit. Devant, du plastique, dont les reflets sont blancs. Derrière,
//! de l'or, dont les reflets sont dorés.
//!
//! Le trajet de la lumière :
//! 1. le jeu pose un composant `Light` sur une entité : le soleil, deux ampoules qui tournent, et le phare d'un robot, qui le suit grâce à
//!    `ChildOf` ;
//! 2. `Scene::build_view` met les lumières allumées dans la `SceneView`. Le jeu y ajoute la lumière ambiante ;
//! 3. `LightPass` les envoie au GPU avec `push_lighting` ;
//! 4. `lit.frag` inclut `lighting.glsl`, le fichier du moteur qui calcule l'éclairage.
//!
//! Il a besoin de Windows, seul système dont le binding sait créer les surfaces.

mod light_pass;
mod panels;
mod renderer;
mod workshop;

use std::time::Duration;

use bevy_ecs::prelude::With;
use oxydoras_core::application::Application;
use oxydoras_core::application::config::{EngineConfig, WindowConfig};
use oxydoras_core::application::game_state::{FrameContext, GameState, GameStateCommands};
use oxydoras_core::error::{ErrorReport, GameError};
use oxydoras_core::glam::Vec3;
use oxydoras_core::input::KeyCode;
use oxydoras_core::rendering::asset::Assets;
use oxydoras_core::rendering::debug::{CommandReader, command_channel};
use oxydoras_core::scene::{Cameras, FreeCameraController, Light, Scene, SceneView};
use oxydoras_example::{FREE_CAMERA, QUIT, STATS, print_controls};

use crate::panels::{LightSettings, WorkshopCommand};
use crate::renderer::LightRenderer;
use crate::workshop::{Bulb, Headlight, Sun};

struct Workshop {
    scene: Scene,
    cameras: Cameras,
    controller: FreeCameraController,
    settings: LightSettings,
    commands: CommandReader<WorkshopCommand>,
    /// L'interface se sert de la souris ou du clavier.
    gui_has_focus: bool,
}

impl Workshop {
    fn new(assets: &Assets, commands: CommandReader<WorkshopCommand>) -> Self {
        let mut scene = Scene::new();
        workshop::spawn(&mut scene, assets);
        let cameras = Cameras::new(workshop::camera());
        let controller = FreeCameraController::new(cameras.main_id());
        let mut state = Self { scene, cameras, controller, settings: LightSettings::default(), commands, gui_has_focus: false };
        state.apply_settings();
        state
    }

    /// Une lumière à 0 est éteinte. `Hidden` l'éteindrait aussi, mais cacherait l'ampoule avec elle.
    fn apply_settings(&mut self) {
        let LightSettings { sun, bulbs, headlight, headlight_angle, .. } = self.settings;
        let world = self.scene.world_mut();
        for mut light in world.query_filtered::<&mut Light, With<Sun>>().iter_mut(world) {
            light.intensity = sun;
        }
        for mut light in world.query_filtered::<&mut Light, With<Bulb>>().iter_mut(world) {
            light.intensity = bulbs;
        }
        for mut light in world.query_filtered::<&mut Light, With<Headlight>>().iter_mut(world) {
            *light = workshop::headlight(headlight, headlight_angle.to_radians());
        }
    }
}

impl GameState for Workshop {
    fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
        // Une liste, pour que `apply_settings` puisse emprunter tout l'état.
        for command in self.commands.read().collect::<Vec<_>>() {
            match command {
                WorkshopCommand::SetLights(settings) => {
                    self.settings = settings;
                    self.apply_settings();
                }
                WorkshopCommand::SetGuiFocus(focus) => self.gui_has_focus = focus,
            }
        }

        if frame.input.is_key_pressed(KeyCode::Escape) {
            commands.clear();
        }
        if !self.gui_has_focus {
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
        view.ambient_light = Vec3::splat(self.settings.ambient);
        self.scene.build_view(interpolation, view);
        Ok(())
    }
}

fn main() -> Result<(), ErrorReport> {
    tracing_subscriber::fmt().init();
    print_controls(&[&[("Panneau « Lumières »", "régler le soleil, les ampoules, le phare et la lumière ambiante")], FREE_CAMERA, STATS, QUIT]);

    let config = EngineConfig {
        window: WindowConfig { title: "Oxydoras : lumières".to_string(), width: 1280, height: 720, ..Default::default() },
        ..Default::default()
    };
    // Le jeu remplit `assets`, le `Renderer` vide `updates`.
    let (assets, updates) = Assets::new();
    // Les panneaux envoient, l'état reçoit.
    let (sender, receiver) = command_channel();
    Application::new(config, Box::new(Workshop::new(&assets, receiver)), |context| Ok(Box::new(LightRenderer::new(context, updates, sender)?))).run()?;
    Ok(())
}
