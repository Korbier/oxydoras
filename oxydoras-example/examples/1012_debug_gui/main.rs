//! La galerie de l'exemple 1011, avec un panneau pour régler le rendu pendant que le jeu tourne :
//! `cargo run -p oxydoras-example --example 1012_debug_gui`
//!
//! - F1 pour montrer ou cacher l'interface ;
//! - ZQSD ou les flèches pour se déplacer, page précédente et page suivante pour monter et descendre ;
//! - la souris, bouton droit tenu, pour regarder autour de soi ;
//! - Échap pour quitter.
//!
//! Ce qu'il faut écrire :
//! 1. les panneaux, et l'enum de ce qu'ils peuvent demander au jeu : voir `panels.rs` ;
//! 2. dans le `Renderer`, une `GuiPass`, la dernière du graphe, qui reçoit les panneaux ;
//! 3. dans `main`, un canal entre les panneaux et l'état du jeu ;
//! 4. dans l'état, la lecture du canal, au début de chaque frame.
//!
//! Le moteur donne les entrées à tout le monde. Les panneaux préviennent donc l'état quand ils se servent de la souris ou du clavier.
//!
//! « Démo de Dear ImGui » ouvre une fenêtre qui montre tout ce que la bibliothèque sait faire. Un panneau se range au bord d'un autre en le
//! faisant glisser par son titre.
//!
//! Il a besoin de Windows, seul système dont le binding sait créer les surfaces.

// La scène et sa passe sont celles de l'exemple 1011.
#[path = "../1011_hdr/gallery.rs"]
mod gallery;
#[path = "../1011_hdr/lit_scene_pass.rs"]
mod lit_scene_pass;
mod panels;
mod renderer;

use std::time::Duration;

use oxydoras_core::application::Application;
use oxydoras_core::rendering::asset::Assets;
use oxydoras_core::rendering::debug::{CommandReader, command_channel};
use oxydoras_core::application::config::{EngineConfig, WindowConfig};
use oxydoras_core::error::{ErrorReport, GameError};
use oxydoras_core::application::game_state::{FrameContext, GameState, GameStateCommands};
use oxydoras_core::input::KeyCode;
use oxydoras_core::scene::{Cameras, FreeCameraController, Scene, SceneView, ToneMapping};
use oxydoras_example::{FREE_CAMERA, QUIT, print_controls};

use crate::panels::{GalleryCommand, GuiFocus};
use crate::renderer::GuiRenderer;

struct Gallery {
    scene: Scene,
    cameras: Cameras,
    controller: FreeCameraController,
    tone_mapping: ToneMapping,
    /// Ce que les panneaux demandent.
    commands: CommandReader<GalleryCommand>,
    gui_focus: GuiFocus,
}

impl Gallery {
    fn new(assets: &Assets, commands: CommandReader<GalleryCommand>) -> Self {
        let mut scene = Scene::new();
        gallery::spawn(&mut scene, assets);
        let cameras = Cameras::new(gallery::camera());
        let controller = FreeCameraController::new(cameras.main_id());
        Self { scene, cameras, controller, tone_mapping: ToneMapping::default(), commands, gui_focus: GuiFocus::default() }
    }
}

impl GameState for Gallery {
    fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
        for command in self.commands.read() {
            match command {
                GalleryCommand::SetToneMapping(tone_mapping) => self.tone_mapping = tone_mapping,
                GalleryCommand::SetGuiFocus(focus) => self.gui_focus = focus,
            }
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
        view.tone_mapping = self.tone_mapping;
        self.scene.build_view(interpolation, view);
        Ok(())
    }
}

fn main() -> Result<(), ErrorReport> {
    tracing_subscriber::fmt().init();
    print_controls(&[&[("F1", "montrer ou cacher l'interface"), ("Panneau « Rendu »", "choisir la courbe et l'exposition, ouvrir la démo de Dear ImGui")], FREE_CAMERA, QUIT]);

    let config = EngineConfig {
        window: WindowConfig { title: "Oxydoras : interface de débogage".to_string(), width: 1280, height: 720, ..Default::default() },
        ..Default::default()
    };
    // Le jeu remplit `assets`, le `Renderer` vide `updates`.
    let (assets, updates) = Assets::new();
    // Les panneaux envoient, l'état reçoit.
    let (sender, receiver) = command_channel();
    Application::new(config, Box::new(Gallery::new(&assets, receiver)), |context| Ok(Box::new(GuiRenderer::new(context, updates, gallery::lamps(), sender)?))).run()?;
    Ok(())
}
