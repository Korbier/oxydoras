//! Le village de l'exemple 1010, comme sur une vieille console : `cargo run -p oxydoras-example --example 1028_retro_effects`
//!
//! - P pour enlever les gros pixels, et les remettre ;
//! - C pour enlever l'écran cathodique, et le remettre ;
//! - ZQSD ou les flèches pour se déplacer, page précédente et page suivante pour monter et descendre ;
//! - la souris, bouton droit tenu, pour regarder autour de soi ;
//! - Échap pour quitter.
//!
//! Les deux effets sont des `FullScreenPass` fournies par le moteur. Ils vont bien ensemble : chaque rangée de gros pixels a sa ligne sur
//! l'écran cathodique.
//!
//! Il a besoin de Windows, seul système dont le binding sait créer les surfaces.

mod renderer;
// La scène et sa passe sont celles de l'exemple 1010.
#[path = "../1010_render_graph/scene_pass.rs"]
mod scene_pass;
#[path = "../1010_render_graph/village.rs"]
mod village;

use std::collections::BTreeSet;
use std::time::Duration;

use oxydoras_core::application::Application;
use oxydoras_core::rendering::asset::Assets;
use oxydoras_core::application::config::{EngineConfig, WindowConfig};
use oxydoras_core::error::{ErrorReport, GameError};
use oxydoras_core::application::game_state::{FrameContext, GameState, GameStateCommands};
use oxydoras_core::input::KeyCode;
use oxydoras_core::scene::{Cameras, FreeCameraController, Scene, SceneView};
use oxydoras_example::{FREE_CAMERA, QUIT, print_controls};

use crate::renderer::RetroRenderer;

/// Chaque touche coupe ou remet la passe qui porte ce nom.
const SWITCHES: [(KeyCode, &str); 2] = [(KeyCode::KeyP, "pixel art"), (KeyCode::KeyC, "écran cathodique")];

struct Village {
    scene: Scene,
    cameras: Cameras,
    controller: FreeCameraController,
    /// Recopiées dans la vue à chaque frame.
    disabled_passes: BTreeSet<String>,
}

impl Village {
    fn new(assets: &Assets) -> Self {
        let mut scene = Scene::new();
        village::spawn(&mut scene, assets);

        let cameras = Cameras::new(village::camera());
        let controller = FreeCameraController::new(cameras.main_id());
        Self { scene, cameras, controller, disabled_passes: BTreeSet::new() }
    }
}

impl GameState for Village {
    fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
        if frame.input.is_key_pressed(KeyCode::Escape) {
            commands.clear();
        }
        for (key, pass) in SWITCHES {
            if frame.input.is_key_pressed(key) && !self.disabled_passes.remove(pass) {
                self.disabled_passes.insert(pass.to_string());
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
        view.disabled_passes = self.disabled_passes.clone();
        self.scene.build_view(interpolation, view);
        Ok(())
    }
}

fn main() -> Result<(), ErrorReport> {
    tracing_subscriber::fmt().init();
    print_controls(&[&[("P", "enlever ou remettre les gros pixels"), ("C", "enlever ou remettre l'écran cathodique")], FREE_CAMERA, QUIT]);

    let config = EngineConfig {
        window: WindowConfig { title: "Oxydoras : effets rétro".to_string(), width: 1280, height: 720, ..Default::default() },
        ..Default::default()
    };
    // Le jeu remplit `assets`, le `Renderer` vide `updates`.
    let (assets, updates) = Assets::new();
    Application::new(config, Box::new(Village::new(&assets)), |context| Ok(Box::new(RetroRenderer::new(context, updates)?))).run()?;
    Ok(())
}
