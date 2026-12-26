//! Les états du jeu : menu, partie, pause...
//!
//! Ils forment une pile, tenue par [`GameStateManager`]. L'état du dessus reçoit les entrées. Ouvrir un menu pause, c'est le poser sur
//! la partie ; le fermer, c'est l'enlever.
//!
//! ```
//! use std::time::Duration;
//! use oxydoras_core::game_state::{FrameContext, GameState, GameStateCommands, GameStateError};
//! use oxydoras_core::input::KeyCode;
//!
//! struct Level;
//! struct Pause;
//!
//! impl GameState for Level {
//!     fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameStateError> {
//!         if frame.input.is_key_pressed(KeyCode::Escape) {
//!             commands.push(Box::new(Pause));
//!         }
//!         Ok(())
//!     }
//!
//!     fn update(&mut self, step: Duration, commands: &mut GameStateCommands) -> Result<(), GameStateError> {
//!         // Faire avancer le jeu d'une durée `step`. Rien n'arrive ici pendant la pause.
//!         Ok(())
//!     }
//! }
//!
//! impl GameState for Pause {
//!     fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameStateError> {
//!         if frame.input.is_key_pressed(KeyCode::Escape) {
//!             commands.pop();
//!         }
//!         Ok(())
//!     }
//! }
//! ```

mod game_state_commands;
mod game_state_manager;

pub use game_state_commands::GameStateCommands;
pub use game_state_manager::GameStateManager;

use std::time::Duration;
use crate::input::InputView;

/// L'erreur d'un état. Le jeu a ses propres erreurs, que le moteur ne connaît pas : `?` les accepte toutes.
pub type GameStateError = Box<dyn std::error::Error>;

/// Ce qu'un état sait de la frame en cours.
#[derive(Debug, Clone, Default)]
pub struct FrameContext {
    /// Le numéro de la frame, à partir de 0.
    pub index: u64,

    /// Le temps écoulé depuis la frame précédente, pour ce qui avance à chaque image, comme une caméra.
    pub elapsed: Duration,

    pub input: InputView,
}

/// Une situation du jeu, avec ses propres règles. Toutes les fonctions sont facultatives.
pub trait GameState {
    /// L'état arrive sur la pile. S'il échoue, il n'y est pas ajouté, et `on_exit` n'est pas appelé.
    fn on_enter(&mut self) -> Result<(), GameStateError> {
        Ok(())
    }

    /// L'état quitte la pile, y compris quand le jeu se ferme.
    fn on_exit(&mut self) -> Result<(), GameStateError> {
        Ok(())
    }

    /// Une fois par frame, seulement pour l'état du dessus.
    fn input(&mut self, _frame: &FrameContext, _commands: &mut GameStateCommands) -> Result<(), GameStateError> {
        Ok(())
    }

    /// Une fois par pas de simulation, donc zéro, une ou plusieurs fois par frame. Les entrées n'y sont pas : un appui serait raté, ou
    /// vu deux fois. Retenir dans `input` ce que le joueur demande, puis l'appliquer ici.
    fn update(&mut self, _step: Duration, _commands: &mut GameStateCommands) -> Result<(), GameStateError> {
        Ok(())
    }

    /// Si `true`, les états en dessous n'avancent plus : c'est ce qu'on attend d'un menu pause. Avec `false`, ils continuent : c'est le
    /// cas d'un affichage posé sur le jeu, comme un score.
    fn blocks_update_below(&self) -> bool {
        true
    }
}
