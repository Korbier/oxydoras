use std::time::Duration;
use crate::common::error::CoreError;
use crate::engine::engine_context::EngineContext;
use crate::frame::frame_context::FrameContext;
use crate::game_state::game_state::GameState;
use crate::game_state::game_state_command::GameStateCommand;

pub struct GameStateManager {
    states: Vec<Box<dyn GameState>>,
}

impl GameStateManager {

    pub fn new(engine_context: &mut EngineContext, mut initial_state: Box<dyn GameState>) -> Result<GameStateManager, CoreError> {

        let mut game_state_manager = GameStateManager {
            states: Vec::new(),
        };

        initial_state.on_enter(engine_context).map_err(|err| CoreError::GenericError(err.to_string()))?;
        game_state_manager.states.push(initial_state);

        Ok(game_state_manager)

    }

}

impl GameStateManager {

    pub(crate) fn is_running(&self) -> bool {
        !self.states.is_empty()
    }

    pub fn input(&mut self, engine: &mut EngineContext, frame: &mut FrameContext,) -> Result<(), CoreError> {

        if let Some(state) = self.states.last_mut() {
            state.input(engine, frame)?;
        }

        Ok(())

    }

    pub fn update(&mut self, engine: &mut EngineContext, frame: &mut FrameContext, dt: Duration,) -> Result<(), CoreError> {

        // Meme logique que `build_views` (ci-dessous), mais avec la semantique inverse par defaut :
        // on cherche, en descendant depuis le sommet de la pile, le premier etat (le plus haut) qui
        // bloque l'update de ce qu'il y a en dessous de lui. Tant qu'aucun etat ne bloque, on continue
        // de descendre — donc par defaut (blocks_update_below() == true) seul le sommet est mis a
        // jour, comme avant ce correctif ; mais un etat qui redefinit blocks_update_below() a false
        // (ex. un HUD/overlay) laisse l'etat en dessous continuer de recevoir update().
        let mut first = self.states.len().saturating_sub(1);

        for (index, state) in self.states.iter().enumerate().rev() {
            if state.blocks_update_below() {
                first = index;
                break;
            }
        }

        for state in &mut self.states[first..] {
            state.update(engine, frame, dt)?;
        }

        Ok(())

    }

    pub fn execute_commands(&mut self, engine: &mut EngineContext, frame: &mut FrameContext,) -> Result<(), CoreError> {

        while let Some(command) = frame.commands.state_commands.pop() {

            match command {

                GameStateCommand::Push(mut state) => {
                    state.on_enter(engine)?;
                    self.states.push(state);
                }

                GameStateCommand::Pop => {
                    if let Some(mut state) = self.states.pop() {
                        state.on_exit(engine)?;
                    }
                }

                GameStateCommand::Clear => {
                    while let Some(mut state) = self.states.pop() {
                        state.on_exit(engine)?;
                    }
                }

            }

        }

        if let Some(state) = self.states.last_mut() {
            state.execute_commands(engine, frame)?;
        }

        Ok(())

    }

    pub fn build_views(&mut self, _engine: &mut EngineContext, frame: &mut FrameContext,) -> Result<(), CoreError> {

        let mut first = 0;

        for (index, state) in self.states.iter().enumerate().rev() {
            if state.blocks_render_below() {
                first = index;
                break;
            }
        }

        for state in &mut self.states[first..] {
            state.build_views(frame)?;
        }

        Ok(())

    }

}
