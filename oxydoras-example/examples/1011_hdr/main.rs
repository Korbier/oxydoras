//! Quatre lampes, de la plus faible à la plus forte, pour comparer les courbes de tone mapping :
//! `cargo run -p oxydoras-example --example 1011_hdr`
//!
//! - Espace pour changer de courbe, dont le nom s'affiche dans la console ;
//! - R pour éclaircir l'image, F pour l'assombrir ;
//! - ZQSD ou les flèches pour se déplacer, page précédente et page suivante pour monter et descendre ;
//! - la souris, bouton droit tenu, pour regarder autour de soi ;
//! - F1 pour ouvrir ou fermer la fenêtre des mesures de temps ;
//! - Échap pour quitter.
//!
//! Le trajet de la lumière :
//! 1. `LitScenePass`, écrite par le jeu, dessine dans une image en `HDR_FORMAT`. Près de la dernière lampe, un mur blanc dépasse largement 1 ;
//! 2. `FullScreenPass::tone_mapping`, fournie par le moteur, multiplie la lumière selon l'exposition, puis la ramène entre 0 et 1 ;
//! 3. le jeu choisit la courbe et l'exposition dans `SceneView::tone_mapping`, à chaque frame.
//!
//! Les lampes sont celles de l'exemple, sans ombre ni reflet. Celles du moteur sont dans l'exemple 1019.
//!
//! Il a besoin de Windows, seul système dont le binding sait créer les surfaces.

mod gallery;
mod lit_scene_pass;
mod renderer;

use std::time::Duration;

use oxydoras_core::application::Application;
use oxydoras_core::rendering::asset::Assets;
use oxydoras_core::application::config::{EngineConfig, WindowConfig};
use oxydoras_core::error::{ErrorReport, GameError};
use oxydoras_core::application::game_state::{FrameContext, GameState, GameStateCommands};
use oxydoras_core::input::KeyCode;
use oxydoras_core::scene::{Cameras, FreeCameraController, Scene, SceneView, ToneCurve, ToneMapping};
use oxydoras_example::{FREE_CAMERA, QUIT, STATS, print_controls};
use tracing::info;

use crate::renderer::HdrRenderer;

const CURVES: [ToneCurve; 3] = [ToneCurve::Neutral, ToneCurve::Aces, ToneCurve::Reinhard];

struct Gallery {
    scene: Scene,
    cameras: Cameras,
    controller: FreeCameraController,
    curve: usize,
    exposure: f32,
}

impl Gallery {
    fn new(assets: &Assets) -> Self {
        let mut scene = Scene::new();
        gallery::spawn(&mut scene, assets);
        let cameras = Cameras::new(gallery::camera());
        let controller = FreeCameraController::new(cameras.main_id());
        Self { scene, cameras, controller, curve: 0, exposure: 0.0 }
    }

    fn tone_mapping(&self) -> ToneMapping {
        ToneMapping { curve: CURVES[self.curve], exposure: self.exposure }
    }
}

impl GameState for Gallery {
    fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
        let input = &frame.input;
        if input.is_key_pressed(KeyCode::Escape) {
            commands.clear();
        }
        let before = self.tone_mapping();
        if input.is_key_pressed(KeyCode::Space) {
            self.curve = (self.curve + 1) % CURVES.len();
        }
        if input.is_key_pressed(KeyCode::KeyR) {
            self.exposure += 0.5;
        }
        if input.is_key_pressed(KeyCode::KeyF) {
            self.exposure -= 0.5;
        }
        let after = self.tone_mapping();
        if after != before {
            info!("Courbe {:?}, exposition {:+}", after.curve, after.exposure);
        }
        self.controller.update(&mut self.cameras, input, frame.elapsed);
        Ok(())
    }

    fn update(&mut self, step: Duration, _commands: &mut GameStateCommands) -> Result<(), GameError> {
        self.scene.update(step);
        Ok(())
    }

    fn build_view(&mut self, interpolation: f32, view: &mut SceneView) -> Result<(), GameError> {
        view.cameras = self.cameras.clone();
        view.tone_mapping = self.tone_mapping();
        self.scene.build_view(interpolation, view);
        Ok(())
    }
}

fn main() -> Result<(), ErrorReport> {
    tracing_subscriber::fmt().init();
    print_controls(&[&[("Espace", "changer de courbe de tone mapping"), ("R / F", "éclaircir / assombrir l'image")], FREE_CAMERA, STATS, QUIT]);

    let config = EngineConfig {
        window: WindowConfig { title: "Oxydoras : HDR et tone mapping".to_string(), width: 1280, height: 720, ..Default::default() },
        ..Default::default()
    };
    // Le jeu remplit `assets`, le `Renderer` vide `updates`.
    let (assets, updates) = Assets::new();
    Application::new(config, Box::new(Gallery::new(&assets)), |context| Ok(Box::new(HdrRenderer::new(context, updates, gallery::lamps())?))).run()?;
    Ok(())
}
