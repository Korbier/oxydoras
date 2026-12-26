//! La galerie de l'exemple 011, avec un panneau pour régler le rendu pendant que le jeu tourne :
//! `cargo run -p oxydoras-example --example 012_debug_gui`
//!
//! - F1 pour montrer ou cacher l'interface ;
//! - ZQSD ou les flèches pour se déplacer, page précédente et page suivante pour monter et descendre ;
//! - la souris, bouton droit tenu, pour regarder autour de soi ;
//! - Échap pour quitter.
//!
//! Ce qu'il faut écrire :
//! 1. dans le `Renderer`, une `GuiPass`, la dernière du graphe ;
//! 2. dans l'état du jeu, `build_gui`, qui décrit les panneaux à chaque image. Un curseur change directement une variable du jeu.
//!
//! Le clavier et la souris vont à l'interface d'abord : un clic sur un panneau n'arrive pas au jeu, ni une lettre tapée dans un champ.
//!
//! « Démo de Dear ImGui » ouvre une fenêtre qui montre tout ce que la bibliothèque sait faire. Un panneau se range au bord d'un autre en le
//! faisant glisser par son titre.
//!
//! Il a besoin de Windows, seul système dont le binding sait créer les surfaces.

// La scène et sa passe sont celles de l'exemple 011.
#[path = "../011_hdr/gallery.rs"]
mod gallery;
#[path = "../011_hdr/lit_scene_pass.rs"]
mod lit_scene_pass;
mod renderer;

use std::time::Duration;

use oxydoras_core::application::Application;
use oxydoras_core::asset::Assets;
use oxydoras_core::config::{EngineConfig, WindowConfig};
use oxydoras_core::error::{ErrorReport, GameError};
use oxydoras_core::game_state::{FrameContext, GameState, GameStateCommands};
use oxydoras_core::gui::Ui;
use oxydoras_core::gui::imgui::Condition;
use oxydoras_core::input::KeyCode;
use oxydoras_core::scene::{Cameras, FreeCameraController, Scene, SceneView, ToneCurve, ToneMapping};

use crate::renderer::GuiRenderer;

struct Gallery {
    scene: Scene,
    cameras: Cameras,
    controller: FreeCameraController,
    tone_mapping: ToneMapping,
    show_gui: bool,
    show_demo: bool,
}

impl Gallery {
    fn new(assets: &Assets) -> Self {
        let mut scene = Scene::new();
        gallery::spawn(&mut scene, assets);
        let cameras = Cameras::new(gallery::camera());
        let controller = FreeCameraController::new(cameras.main_id());
        Self { scene, cameras, controller, tone_mapping: ToneMapping::default(), show_gui: true, show_demo: false }
    }
}

impl GameState for Gallery {
    fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
        if frame.input.is_key_pressed(KeyCode::Escape) {
            commands.clear();
        }
        if frame.input.is_key_pressed(KeyCode::F1) {
            self.show_gui = !self.show_gui;
        }
        self.controller.update(&mut self.cameras, &frame.input, frame.elapsed);
        Ok(())
    }

    fn update(&mut self, step: Duration, _commands: &mut GameStateCommands) -> Result<(), GameError> {
        self.scene.update(step);
        Ok(())
    }

    fn build_gui(&mut self, ui: &Ui) -> Result<(), GameError> {
        if !self.show_gui {
            return Ok(());
        }
        ui.window("Rendu").position([20.0, 20.0], Condition::FirstUseEver).size([330.0, 260.0], Condition::FirstUseEver).build(|| {
            ui.text(format!("{:.0} images par seconde", ui.io().framerate()));

            ui.separator_with_text("Tone mapping");
            for curve in [ToneCurve::Neutral, ToneCurve::Aces, ToneCurve::Reinhard] {
                if ui.radio_button(format!("{curve:?}"), self.tone_mapping.curve == curve) {
                    self.tone_mapping.curve = curve;
                }
            }
            ui.slider("exposition", &mut self.tone_mapping.exposure, -4.0, 4.0);
            if ui.button("Réglages de départ") {
                self.tone_mapping = ToneMapping::default();
            }

            ui.separator();
            ui.checkbox("Démo de Dear ImGui", &mut self.show_demo);
        });
        if self.show_demo {
            ui.show_demo_window(&mut self.show_demo);
        }
        Ok(())
    }

    fn build_view(&mut self, interpolation: f32, view: &mut SceneView) -> Result<(), GameError> {
        view.cameras = self.cameras.clone();
        view.tone_mapping = self.tone_mapping;
        self.scene.build_view(interpolation, view);
        Ok(())
    }
}

fn main() -> Result<(), ErrorReport> {
    tracing_subscriber::fmt().init();

    let config = EngineConfig {
        window: WindowConfig { title: "Oxydoras : interface de débogage".to_string(), width: 1280, height: 720, ..Default::default() },
        ..Default::default()
    };
    // Le jeu remplit `assets`, le `Renderer` vide `updates`.
    let (assets, updates) = Assets::new();
    Application::new(config, Box::new(Gallery::new(&assets)), |context| Ok(Box::new(GuiRenderer::new(context, updates, gallery::lamps())?))).run()?;
    Ok(())
}
