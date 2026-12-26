use std::time::Duration;
use crate::error::{CoreError, keep_first};
use crate::game_state::game_state_commands::GameStateCommand;
use crate::game_state::{FrameContext, GameState, GameStateCommands};
use crate::gui::Ui;
use crate::scene::SceneView;

/// La pile d'états. Le dernier est celui du dessus.
pub struct GameStateManager {
    states: Vec<Box<dyn GameState>>,
}

impl GameStateManager {
    pub fn new(initial_state: Box<dyn GameState>) -> Result<Self, CoreError> {
        let mut manager = Self { states: Vec::new() };
        manager.push(initial_state)?;
        Ok(manager)
    }

    /// Faux quand la pile est vide : il n'y a plus rien à faire tourner.
    pub fn is_running(&self) -> bool {
        !self.states.is_empty()
    }

    /// À appeler une fois par frame.
    pub fn input(&mut self, frame: &FrameContext) -> Result<(), CoreError> {
        let mut commands = GameStateCommands::default();
        if let Some(state) = self.states.last_mut() {
            state.input(frame, &mut commands)?;
        }
        self.execute(commands)
    }

    /// À appeler une fois par pas de simulation. Les états avancent du plus bas au plus haut.
    ///
    /// Les commandes sont appliquées à chaque pas, sans attendre la fin de la frame : un état qui demande un écran de fin quand le
    /// joueur meurt le demanderait sinon plusieurs fois, si la frame compte plusieurs pas.
    pub fn update(&mut self, step: Duration) -> Result<(), CoreError> {
        let mut commands = GameStateCommands::default();
        let first = self.first_updated();
        for state in &mut self.states[first..] {
            state.update(step, &mut commands)?;
        }
        self.execute(commands)
    }

    /// Les panneaux de débogage des états visibles. À appeler une fois par frame, avant `build_view`.
    pub fn build_gui(&mut self, ui: &Ui) -> Result<(), CoreError> {
        let first_visible = self.first_visible();
        for state in &mut self.states[first_visible..] {
            state.build_gui(ui)?;
        }
        Ok(())
    }

    /// Ce que les états visibles montrent. À appeler une fois par frame, après les pas de simulation.
    ///
    /// `interpolation` vient de [`FrameClock::interpolation`](crate::frame_clock::FrameClock::interpolation).
    pub fn build_view(&mut self, interpolation: f32) -> Result<SceneView, CoreError> {
        let mut view = SceneView::default();
        let first_updated = self.first_updated();
        let first_visible = self.first_visible();
        for (index, state) in self.states.iter_mut().enumerate().skip(first_visible) {
            // L'horloge tourne encore pendant la pause : sans ce 1, un état arrêté tremblerait entre ses deux dernières positions.
            state.build_view(if index < first_updated { 1.0 } else { interpolation }, &mut view)?;
        }
        Ok(view)
    }

    /// Enlève tous les états, du plus haut au plus bas. À appeler quand le jeu se ferme, même après une erreur.
    ///
    /// Si l'un d'eux échoue, les autres sont enlevés quand même, et la première erreur est renvoyée. Les suivantes vont dans les journaux.
    pub fn clear(&mut self) -> Result<(), CoreError> {
        let mut result = Ok(());
        while self.is_running() {
            result = keep_first(result, self.pop());
        }
        result
    }

    /// L'état le plus bas qui avance encore.
    fn first_updated(&self) -> usize {
        self.states.iter().rposition(|state| state.blocks_update_below()).unwrap_or(0)
    }

    /// L'état le plus bas qui se voit encore.
    fn first_visible(&self) -> usize {
        self.states.iter().rposition(|state| state.blocks_render_below()).unwrap_or(0)
    }

    fn execute(&mut self, commands: GameStateCommands) -> Result<(), CoreError> {
        for command in commands.commands {
            match command {
                GameStateCommand::Push(state) => self.push(state)?,
                GameStateCommand::Pop => self.pop()?,
                GameStateCommand::Clear => self.clear()?,
            }
        }
        Ok(())
    }

    fn push(&mut self, mut state: Box<dyn GameState>) -> Result<(), CoreError> {
        state.on_enter()?;
        self.states.push(state);
        Ok(())
    }

    fn pop(&mut self) -> Result<(), CoreError> {
        if let Some(mut state) = self.states.pop() {
            state.on_exit()?;
        }
        Ok(())
    }
}
