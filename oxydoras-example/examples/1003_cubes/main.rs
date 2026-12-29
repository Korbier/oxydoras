//! Des cubes en 3D, et une caméra libre : `cargo run -p oxydoras-example --example 1003_cubes`
//!
//! - ZQSD ou les flèches pour se déplacer, page précédente et page suivante pour monter et descendre ;
//! - la souris, bouton droit tenu, pour regarder autour de soi ;
//! - F1 pour ouvrir ou fermer la fenêtre des mesures de temps ;
//! - Échap pour quitter.
//!
//! Le chemin de la caméra jusqu'à l'écran :
//! 1. `input` la déplace avec un `FreeCameraController` ;
//! 2. `build_view` la montre au rendu, dans la `SceneView` ;
//! 3. dans `renderer.rs`, le `Renderer` envoie sa matrice au shader, à travers la `FrameArena`.
//!
//! Il a besoin de Windows, seul système dont le binding sait créer les surfaces.

mod renderer;

use oxydoras_core::application::Application;
use oxydoras_core::application::config::{EngineConfig, WindowConfig};
use oxydoras_core::error::{ErrorReport, GameError};
use oxydoras_core::application::game_state::{FrameContext, GameState, GameStateCommands};
use oxydoras_core::glam::Vec3;
use oxydoras_core::input::KeyCode;
use oxydoras_core::rendering::debug::StatsOverlay;
use oxydoras_core::scene::{Camera, Cameras, FreeCameraController, SceneView};
use oxydoras_example::{FREE_CAMERA, QUIT, STATS, print_controls};

use crate::renderer::CubesRenderer;

struct Visit {
    cameras: Cameras,
    controller: FreeCameraController,
}

impl Visit {
    fn new() -> Self {
        let mut camera = Camera::new(Vec3::new(6.0, 5.0, 12.0));
        camera.look_at(Vec3::ZERO);

        let cameras = Cameras::new(camera);
        let controller = FreeCameraController::new(cameras.main_id());
        Self { cameras, controller }
    }
}

impl GameState for Visit {
    fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
        if frame.input.is_key_pressed(KeyCode::Escape) {
            commands.clear();
        }
        self.controller.update(&mut self.cameras, &frame.input, frame.elapsed);
        Ok(())
    }

    fn build_view(&mut self, _interpolation: f32, view: &mut SceneView) -> Result<(), GameError> {
        view.cameras = self.cameras.clone();
        Ok(())
    }
}

fn main() -> Result<(), ErrorReport> {
    tracing_subscriber::fmt().init();
    print_controls(&[FREE_CAMERA, STATS, QUIT]);

    let config = EngineConfig {
        window: WindowConfig { title: "Oxydoras : cubes".to_string(), width: 1280, height: 720, ..Default::default() },
        ..Default::default()
    };
    // Le `Renderer` n'a pas de render graph : `StatsOverlay` le mesure, et ajoute la fenêtre que F1 ouvre.
    Application::new(config, Box::new(Visit::new()), |context| Ok(Box::new(StatsOverlay::new(context, CubesRenderer::new(context)?)?))).run()?;
    Ok(())
}
