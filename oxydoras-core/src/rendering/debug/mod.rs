//! L'interface de débogage : des panneaux pour observer et régler le jeu pendant qu'il tourne. Ce n'est pas l'interface du jeu.
//!
//! Elle vient de Dear ImGui, par le crate `dear-imgui-rs`, que le jeu nomme [`imgui`]. Rien n'est gardé entre deux frames : les panneaux sont
//! décrits à chaque image.
//!
//! Pour le moteur, c'est une passe de rendu comme une autre : la [`GuiPass`](crate::rendering::passes::GuiPass), la dernière du render graph. Les
//! panneaux ne voient donc que la [`SceneView`](crate::scene::SceneView). Le reste passe par deux canaux, que le jeu crée au démarrage
//! s'il en a besoin :
//!
//! - [`command_channel`] : ce que les panneaux demandent au jeu. Son état lit les commandes à la frame suivante ;
//! - [`value_channel`] : ce que le jeu veut leur montrer en plus de la vue, comme un score.
//!
//! ```text
//! état du jeu ── build_view ──▶ SceneView ──▶ GuiPass : les panneaux ──▶ la fenêtre
//!    ▲  │                                            ▲  │
//!    │  └───────── value_channel : un score ─────────┘  │
//!    └───────── command_channel : les commandes ────────┘
//! ```
//!
//! ```
//! use oxydoras_core::error::GameError;
//! use oxydoras_core::application::game_state::{FrameContext, GameState, GameStateCommands};
//! use oxydoras_core::rendering::debug::{CommandReader, CommandSender, Ui};
//! use oxydoras_core::scene::SceneView;
//!
//! #[derive(Debug)] // pour les traces
//! enum LevelCommand {
//!     SetExposure(f32),
//! }
//!
//! // À donner à `GuiPass::new`, avec le bout du `command_channel` qui envoie.
//! fn panels(commands: CommandSender<LevelCommand>) -> impl FnMut(&Ui, &SceneView) {
//!     move |ui, view| {
//!         ui.window("Niveau").build(|| {
//!             let mut exposure = view.tone_mapping.exposure;
//!             if ui.slider("exposition", &mut exposure, -4.0, 4.0) {
//!                 commands.send(LevelCommand::SetExposure(exposure));
//!             }
//!         });
//!     }
//! }
//!
//! // L'état garde le bout qui reçoit.
//! struct Level {
//!     commands: CommandReader<LevelCommand>,
//!     exposure: f32,
//! }
//!
//! impl GameState for Level {
//!     fn input(&mut self, _frame: &FrameContext, _commands: &mut GameStateCommands) -> Result<(), GameError> {
//!         for command in self.commands.read() {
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
//! # Les traces
//!
//! Tout ce qui passe par ces canaux laisse une trace `tracing`, au niveau `debug` et sous le nom `gui`. Une valeur n'en laisse une que quand elle
//! change. Pour les voir, le jeu doit accepter ce niveau, par exemple avec un filtre `info,gui=debug` : voir l'exemple `1017_gui_channels`.
//!
//! ```text
//! DEBUG gui: interface -> jeu : SetExposure(1.5)
//! DEBUG gui: reçu par le jeu : SetExposure(1.5)
//! DEBUG gui: jeu -> interface : Hud { score: 10, lives: 5 }
//! ```
//!
//! Une commande envoyée mais pas reçue : l'état en haut de la pile ne lit pas le canal.
//!
//! Quatre fenêtres sont prêtes à l'emploi : [`stats_window`], pour les mesures de temps, [`SceneInspector`], pour regarder et modifier la scène,
//! [`passes_window`], pour couper des passes du render graph, et [`loading_window`], pour suivre un chargement.
//!
//! La première s'ouvre avec F1 grâce à [`StatsPanel`], ou à [`StatsOverlay`] pour un `Renderer` sans render graph.

mod channels;
mod gui_input;
mod loading_window;
mod passes_window;
mod scene_inspector;
mod stats_overlay;
mod stats_panel;
mod stats_window;

pub use channels::{CommandReader, CommandSender, ValueReader, ValueSender, command_channel, value_channel};
pub(crate) use gui_input::send_input;
pub use loading_window::loading_window;
pub use passes_window::passes_window;
pub use scene_inspector::SceneInspector;
pub use stats_overlay::StatsOverlay;
pub use stats_panel::StatsPanel;
pub use stats_window::stats_window;

/// Tout Dear ImGui : les options des fenêtres, les tableaux, les couleurs... Le jeu a ainsi la même version que le moteur.
pub use dear_imgui_rs as imgui;
pub use dear_imgui_rs::Ui;
