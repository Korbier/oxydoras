//! Un village dessiné en trois passes : la scène, ses contours, puis un effet de vieille photo :
//! `cargo run -p oxydoras-example --example 1010_render_graph`
//!
//! - ZQSD ou les flèches pour se déplacer, page précédente et page suivante pour monter et descendre ;
//! - la souris, bouton droit tenu, pour regarder autour de soi ;
//! - F1 pour ouvrir ou fermer la fenêtre des mesures de temps ;
//! - Échap pour quitter.
//!
//! Le trajet d'une image :
//! 1. `ScenePass`, écrite par le jeu, dessine les objets dans une image, au lieu de la fenêtre ;
//! 2. deux `FullScreenPass`, fournies par le moteur, lisent l'image précédente et écrivent la suivante. Pour un effet à toi,
//!    `FullScreenPass::new` prend ton propre shader ;
//! 3. la dernière écrit dans la fenêtre.
//!
//! `renderer.rs` décrit cet enchaînement en quelques lignes. Pour voir la scène sans effet, y donner `window` à `ScenePass` et enlever les deux
//! autres passes. L'exemple `1015_pass_switches` fait la même chose avec des cases à cocher, pendant que le jeu tourne.
//!
//! Il a besoin de Windows, seul système dont le binding sait créer les surfaces.

mod renderer;
mod scene_pass;
mod village;

use std::time::Duration;

use oxydoras_core::application::Application;
use oxydoras_core::rendering::asset::Assets;
use oxydoras_core::application::config::{EngineConfig, WindowConfig};
use oxydoras_core::error::{ErrorReport, GameError};
use oxydoras_core::application::game_state::{FrameContext, GameState, GameStateCommands};
use oxydoras_core::input::KeyCode;
use oxydoras_core::scene::{Cameras, FreeCameraController, Scene, SceneView};
use oxydoras_example::{FREE_CAMERA, QUIT, STATS, print_controls};

use crate::renderer::GraphRenderer;

struct Village {
    scene: Scene,
    cameras: Cameras,
    controller: FreeCameraController,
}

impl Village {
    fn new(assets: &Assets) -> Self {
        let mut scene = Scene::new();
        village::spawn(&mut scene, assets);

        let cameras = Cameras::new(village::camera());
        let controller = FreeCameraController::new(cameras.main_id());
        Self { scene, cameras, controller }
    }
}

impl GameState for Village {
    fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
        if frame.input.is_key_pressed(KeyCode::Escape) {
            commands.clear();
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
    print_controls(&[FREE_CAMERA, STATS, QUIT]);

    let config = EngineConfig {
        window: WindowConfig { title: "Oxydoras : render graph".to_string(), width: 1280, height: 720, ..Default::default() },
        ..Default::default()
    };
    // Le jeu remplit `assets`, le `Renderer` vide `updates`.
    let (assets, updates) = Assets::new();
    Application::new(config, Box::new(Village::new(&assets)), |context| Ok(Box::new(GraphRenderer::new(context, updates)?))).run()?;
    Ok(())
}
