//! Tous les effets plein écran du moteur, à afficher et à cacher : `cargo run -p oxydoras-example --example 1029_effects`
//!
//! - le panneau « Effets » a une case par effet, et deux boutons pour tout afficher ou tout cacher ;
//! - N et B montrent l'effet suivant ou le précédent, tout seul, pour les passer en revue ;
//! - Espace cache les effets, puis les remet, pour comparer avant et après ;
//! - ZQSD ou les flèches pour se déplacer, page précédente et page suivante pour monter et descendre ;
//! - la souris, bouton droit tenu, pour regarder autour de soi ;
//! - F1 pour ouvrir ou fermer la fenêtre des mesures de temps ;
//! - Échap pour quitter.
//!
//! La liste est dans `effects.rs`, et `renderer.rs` les enchaîne. L'ordre est celui du panneau : ceux du haut passent les premiers, et les
//! suivants transforment leur résultat.
//!
//! Tout afficher à la fois ne donne rien de beau, et demande beaucoup au GPU. Deux ou trois qui vont ensemble, en revanche : bloom, anticrénelage et
//! cinéma, ou pixel art et écran cathodique.
//!
//! Il a besoin de Windows, seul système dont le binding sait créer les surfaces.

mod effects;
mod panels;
mod renderer;
mod scene_pass;
mod village;

use std::collections::BTreeSet;
use std::time::Duration;

use oxydoras_core::application::Application;
use oxydoras_core::application::config::{EngineConfig, WindowConfig};
use oxydoras_core::application::game_state::{FrameContext, GameState, GameStateCommands};
use oxydoras_core::error::{ErrorReport, GameError};
use oxydoras_core::glam::Vec3;
use oxydoras_core::input::KeyCode;
use oxydoras_core::rendering::asset::Assets;
use oxydoras_core::rendering::debug::{CommandReader, command_channel};
use oxydoras_core::scene::{Cameras, FreeCameraController, Scene, SceneView};
use oxydoras_example::{FREE_CAMERA, QUIT, STATS, print_controls};

use crate::panels::EffectCommand;
use crate::renderer::EffectRenderer;

struct Village {
    scene: Scene,
    cameras: Cameras,
    controller: FreeCameraController,
    commands: CommandReader<EffectCommand>,
    /// L'interface se sert de la souris ou du clavier.
    gui_has_focus: bool,
    /// Les effets choisis.
    shown: BTreeSet<&'static str>,
    /// Avec Espace : aucun effet ne s'affiche, mais le choix est gardé.
    is_paused: bool,
}

impl Village {
    fn new(assets: &Assets, commands: CommandReader<EffectCommand>) -> Self {
        let mut scene = Scene::new();
        village::spawn(&mut scene, assets);
        let cameras = Cameras::new(village::camera());
        let controller = FreeCameraController::new(cameras.main_id());
        Self {
            scene,
            cameras,
            controller,
            commands,
            gui_has_focus: false,
            shown: BTreeSet::from(["bloom", "anticrénelage"]),
            is_paused: false,
        }
    }

    /// Ne montre que l'effet qui est `offset` places après celui d'avant. S'il y en avait plusieurs, repart du dernier de la liste.
    fn show_next(&mut self, offset: isize) {
        let names: Vec<_> = effects::names().collect();
        let last = names.iter().rposition(|name| self.shown.contains(name));
        let next = match last {
            Some(last) => (last as isize + offset).rem_euclid(names.len() as isize) as usize,
            None if offset > 0 => 0,
            None => names.len() - 1,
        };
        self.shown = BTreeSet::from([names[next]]);
        self.is_paused = false;
        println!("Effet : {}", names[next]);
    }
}

impl GameState for Village {
    fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
        for command in self.commands.read() {
            match command {
                EffectCommand::Show(name, true) => _ = self.shown.insert(name),
                EffectCommand::Show(name, false) => _ = self.shown.remove(name),
                EffectCommand::ShowAll => self.shown = effects::names().collect(),
                EffectCommand::HideAll => self.shown.clear(),
                EffectCommand::SetGuiFocus(focus) => {
                    self.gui_has_focus = focus;
                    continue;
                }
            }
            self.is_paused = false;
        }

        if frame.input.is_key_pressed(KeyCode::Escape) {
            commands.clear();
        }
        if frame.input.is_key_pressed(KeyCode::KeyN) {
            self.show_next(1);
        }
        if frame.input.is_key_pressed(KeyCode::KeyB) {
            self.show_next(-1);
        }
        if frame.input.is_key_pressed(KeyCode::Space) {
            self.is_paused = !self.is_paused;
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
        view.ambient_light = Vec3::new(0.16, 0.12, 0.15);
        view.disabled_passes = effects::names().filter(|name| self.is_paused || !self.shown.contains(name)).map(String::from).collect();
        self.scene.build_view(interpolation, view);
        Ok(())
    }
}

fn main() -> Result<(), ErrorReport> {
    tracing_subscriber::fmt().init();
    let effect_controls = &[("Panneau « Effets »", "afficher ou cacher chaque effet, ou tous"), ("N / B", "montrer seulement l'effet suivant / précédent"), ("Espace", "cacher les effets, puis les remettre")];
    print_controls(&[effect_controls, FREE_CAMERA, STATS, QUIT]);

    let config = EngineConfig {
        window: WindowConfig { title: "Oxydoras : tous les effets".to_string(), width: 1280, height: 720, ..Default::default() },
        ..Default::default()
    };
    // Le jeu remplit `assets`, le `Renderer` vide `updates`. Le panneau envoie des commandes, l'état les reçoit.
    let (assets, updates) = Assets::new();
    let (sender, receiver) = command_channel();
    Application::new(config, Box::new(Village::new(&assets, receiver)), |context| Ok(Box::new(EffectRenderer::new(context, updates, sender)?))).run()?;
    Ok(())
}
