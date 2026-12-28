//! Le village de l'exemple 1010, avec une case à cocher par passe : `cargo run -p oxydoras-example --example 1015_pass_switches`
//!
//! - décocher « contours » ou « vieille photo » enlève l'effet, sans relancer le jeu ;
//! - ZQSD ou les flèches pour se déplacer, page précédente et page suivante pour monter et descendre ;
//! - la souris, bouton droit tenu, pour regarder autour de soi ;
//! - Échap pour quitter.
//!
//! Le graphe ne change pas : à la place d'un effet coupé, il recopie l'image, et la passe suivante ne voit pas la différence. Couper « scène »,
//! qui ne lit aucune image, ne laisse que la couleur du ciel.
//!
//! Le temps d'une passe, dans la fenêtre des performances, montre ce que l'effet coûte. Coupée, il reste celui de la copie.
//!
//! Il a besoin de Windows, seul système dont le binding sait créer les surfaces.

mod panels;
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
use oxydoras_core::rendering::debug::{CommandReader, command_channel};
use oxydoras_core::application::config::{EngineConfig, WindowConfig};
use oxydoras_core::error::{ErrorReport, GameError};
use oxydoras_core::application::game_state::{FrameContext, GameState, GameStateCommands};
use oxydoras_core::input::KeyCode;
use oxydoras_core::scene::{Cameras, FreeCameraController, Scene, SceneView};
use oxydoras_example::{FREE_CAMERA, QUIT, print_controls};

use crate::panels::VillageCommand;
use crate::renderer::SwitchRenderer;

struct Village {
    scene: Scene,
    cameras: Cameras,
    controller: FreeCameraController,
    commands: CommandReader<VillageCommand>,
    /// Gardées ici, et recopiées dans la vue à chaque frame. Une touche ou un menu du jeu pourrait aussi les changer.
    disabled_passes: BTreeSet<String>,
    mouse_on_panel: bool,
}

impl Village {
    fn new(assets: &Assets, commands: CommandReader<VillageCommand>) -> Self {
        let mut scene = Scene::new();
        village::spawn(&mut scene, assets);

        let cameras = Cameras::new(village::camera());
        let controller = FreeCameraController::new(cameras.main_id());
        Self { scene, cameras, controller, commands, disabled_passes: BTreeSet::new(), mouse_on_panel: false }
    }
}

impl GameState for Village {
    fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
        for command in self.commands.read() {
            match command {
                VillageCommand::SetDisabledPasses(disabled) => self.disabled_passes = disabled,
                VillageCommand::SetMouseOnPanel(mouse_on_panel) => self.mouse_on_panel = mouse_on_panel,
            }
        }

        if frame.input.is_key_pressed(KeyCode::Escape) {
            commands.clear();
        }
        if !self.mouse_on_panel {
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
        view.disabled_passes = self.disabled_passes.clone();
        self.scene.build_view(interpolation, view);
        Ok(())
    }
}

fn main() -> Result<(), ErrorReport> {
    tracing_subscriber::fmt().init();
    print_controls(&[&[("Cases à cocher", "activer ou couper une passe : scène, contours, vieille photo")], FREE_CAMERA, QUIT]);

    let config = EngineConfig {
        window: WindowConfig { title: "Oxydoras : couper une passe".to_string(), width: 1280, height: 720, ..Default::default() },
        ..Default::default()
    };
    // Le jeu remplit `assets`, le `Renderer` vide `updates`. Les panneaux envoient des commandes, l'état les reçoit.
    let (assets, updates) = Assets::new();
    let (sender, receiver) = command_channel();
    Application::new(config, Box::new(Village::new(&assets, receiver)), |context| Ok(Box::new(SwitchRenderer::new(context, updates, sender)?))).run()?;
    Ok(())
}
