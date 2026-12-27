//! L'interface de débogage : des panneaux pour observer et régler le jeu pendant qu'il tourne. Ce n'est pas l'interface du jeu.
//!
//! Elle vient de Dear ImGui, par le crate `dear-imgui-rs`, que le jeu nomme [`imgui`]. Rien n'est gardé entre deux frames : les panneaux sont
//! décrits à chaque image.
//!
//! Pour le moteur, c'est une passe de rendu comme une autre : la [`GuiPass`](crate::rendering::passes::GuiPass), la dernière du render graph. Les
//! panneaux ne voient donc que la [`SceneView`](crate::scene::SceneView). Pour changer le jeu, ils lui envoient des commandes par un canal, que
//! le jeu crée au démarrage, et que son état vide à la frame suivante :
//!
//! ```text
//! état du jeu ── build_view ──▶ SceneView ──▶ GuiPass : les panneaux ──▶ la fenêtre
//!     ▲                                              │
//!     └───────────── canal : les commandes ──────────┘
//! ```
//!
//! ```
//! use std::sync::mpsc::{Receiver, Sender};
//! use oxydoras_core::error::GameError;
//! use oxydoras_core::application::game_state::{FrameContext, GameState, GameStateCommands};
//! use oxydoras_core::rendering::debug::Ui;
//! use oxydoras_core::scene::SceneView;
//!
//! enum LevelCommand {
//!     SetExposure(f32),
//! }
//!
//! // À donner à `GuiPass::new`, avec le bout du canal qui envoie.
//! fn panels(commands: Sender<LevelCommand>) -> impl FnMut(&Ui, &SceneView) {
//!     move |ui, view| {
//!         ui.window("Niveau").build(|| {
//!             let mut exposure = view.tone_mapping.exposure;
//!             if ui.slider("exposition", &mut exposure, -4.0, 4.0) {
//!                 // N'échoue que si le jeu ne lit plus le canal.
//!                 let _ = commands.send(LevelCommand::SetExposure(exposure));
//!             }
//!         });
//!     }
//! }
//!
//! // L'état garde le bout qui reçoit.
//! struct Level {
//!     commands: Receiver<LevelCommand>,
//!     exposure: f32,
//! }
//!
//! impl GameState for Level {
//!     fn input(&mut self, _frame: &FrameContext, _commands: &mut GameStateCommands) -> Result<(), GameError> {
//!         for command in self.commands.try_iter() {
//!             match command {
//!                 LevelCommand::SetExposure(exposure) => self.exposure = exposure,
//!             }
//!         }
//!         Ok(())
//!     }
//!
//!     fn build_view(&mut self, _interpolation: f32, view: &mut SceneView) -> Result<(), GameError> {
//!         view.tone_mapping.exposure = self.exposure;
//!         Ok(())
//!     }
//! }
//! ```
//!
//! Le jeu reçoit aussi les clics faits sur un panneau, car le moteur ne sait pas qu'il y en a un. Un panneau peut le lui dire par le même
//! canal, avec `ui.io().want_capture_mouse()` et `want_capture_keyboard()` : voir l'exemple `1012_debug_gui` d'`oxydoras-example`.
//!
//! Trois fenêtres sont prêtes à l'emploi : [`stats_window`], pour les mesures de temps, [`SceneInspector`], pour regarder et modifier la scène, et
//! [`passes_window`], pour couper des passes du render graph.

mod gui_input;
mod passes_window;
mod scene_inspector;
mod stats_window;

pub(crate) use gui_input::send_input;
pub use passes_window::passes_window;
pub use scene_inspector::SceneInspector;
pub use stats_window::stats_window;

/// Tout Dear ImGui : les options des fenêtres, les tableaux, les couleurs... Le jeu a ainsi la même version que le moteur.
pub use dear_imgui_rs as imgui;
pub use dear_imgui_rs::Ui;
