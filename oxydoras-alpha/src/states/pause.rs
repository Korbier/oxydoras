use oxydoras_core::{application::game_state::{FrameContext, GameState, GameStateCommands}, error::GameError, input::KeyCode};

pub struct Pause;

impl GameState for Pause {

    fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {

        if frame.input.is_key_pressed(KeyCode::KeyP) {
            commands.pop();
        }

        Ok(())
    }

}