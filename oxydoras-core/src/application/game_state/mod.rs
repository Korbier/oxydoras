//! Les états du jeu : menu, partie, pause...
//!
//! Ils forment une pile, tenue par [`GameStateManager`]. L'état du dessus reçoit les entrées. Ouvrir un menu pause, c'est le poser sur
//! la partie ; le fermer, c'est l'enlever.
//!
//! ```
//! use std::time::Duration;
//! use oxydoras_core::error::GameError;
//! use oxydoras_core::application::game_state::{FrameContext, GameState, GameStateCommands};
//! use oxydoras_core::input::KeyCode;
//!
//! struct Level;
//! struct Pause;
//!
//! impl GameState for Level {
//!     fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
//!         if frame.input.is_key_pressed(KeyCode::Escape) {
//!             commands.push(Box::new(Pause));
//!         }
//!         Ok(())
//!     }
//!
//!     fn update(&mut self, step: Duration, commands: &mut GameStateCommands) -> Result<(), GameError> {
//!         // Faire avancer le jeu d'une durée `step`. Rien n'arrive ici pendant la pause.
//!         Ok(())
//!     }
//! }
//!
//! impl GameState for Pause {
//!     fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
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

use std::sync::Arc;
use std::time::Duration;
use crate::error::GameError;
use crate::input::InputView;
use crate::scene::SceneView;
use crate::application::stats::Stats;

/// Ce qu'un état sait de la frame en cours.
#[derive(Debug, Clone)]
pub struct FrameContext {
    /// Le numéro de la frame, à partir de 0.
    pub index: u64,

    /// Le temps écoulé depuis la frame précédente, pour ce qui avance à chaque image, comme une caméra.
    ///
    /// Après un long blocage, comme un chargement, il est ramené à ce que la simulation rattrape, soit 83 ms : une caméra ne traverse pas un
    /// mur d'un seul coup.
    pub elapsed: Duration,

    pub input: InputView,

    /// L'échelle de l'écran, réglée dans Windows : 1,5 pour 150 %. Pour agrandir une interface, pas la scène.
    pub scale_factor: f32,

    /// Les mesures de temps de la dernière seconde. Voir [`stats`](crate::application::stats).
    pub stats: Arc<Stats>,
}

impl Default for FrameContext {
    fn default() -> Self {
        Self { index: 0, elapsed: Duration::ZERO, input: InputView::default(), scale_factor: 1.0, stats: Arc::default() }
    }
}

/// Une situation du jeu, avec ses propres règles. Toutes les fonctions sont facultatives.
pub trait GameState {
    /// L'état arrive sur la pile. S'il échoue, il n'y est pas ajouté, et `on_exit` n'est pas appelé.
    fn on_enter(&mut self) -> Result<(), GameError> {
        Ok(())
    }

    /// L'état quitte la pile, y compris quand le jeu se ferme.
    fn on_exit(&mut self) -> Result<(), GameError> {
        Ok(())
    }

    /// Une fois par frame, seulement pour l'état du dessus.
    fn input(&mut self, _frame: &FrameContext, _commands: &mut GameStateCommands) -> Result<(), GameError> {
        Ok(())
    }

    /// Une fois par pas de simulation, donc zéro, une ou plusieurs fois par frame. Les entrées n'y sont pas : un appui serait raté, ou
    /// vu deux fois. Retenir dans `input` ce que le joueur demande, puis l'appliquer ici.
    fn update(&mut self, _step: Duration, _commands: &mut GameStateCommands) -> Result<(), GameError> {
        Ok(())
    }

    /// Montre l'état au rendu, une fois par frame, après les `update`. Les états passent du plus bas au plus haut et remplissent la même
    /// vue : celui du dessus complète ou remplace ce que les autres y ont mis.
    ///
    /// `interpolation` va de 0 à 1 : où se trouve la frame entre les deux derniers pas de simulation. Sert à afficher ce qui bouge dans
    /// `update` entre ses deux dernières positions. Vaut 1, la dernière position, pour un état que celui du dessus empêche d'avancer.
    fn build_view(&mut self, _interpolation: f32, _view: &mut SceneView) -> Result<(), GameError> {
        Ok(())
    }

    /// Si `true`, les états en dessous n'avancent plus : c'est ce qu'on attend d'un menu pause. Avec `false`, ils continuent : c'est le
    /// cas d'un affichage posé sur le jeu, comme un score.
    fn blocks_update_below(&self) -> bool {
        true
    }

    /// Si `true`, les états en dessous ne sont plus dessinés : c'est le cas d'un écran qui cache tout. Avec `false`, ils restent visibles,
    /// comme la partie derrière un menu pause.
    fn blocks_render_below(&self) -> bool {
        false
    }
}
