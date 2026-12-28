use oxydoras_core::{application::game_state::{FrameContext, GameState, GameStateCommands}, error::GameError, input::KeyCode};

pub struct GameOver;

impl GameState for GameOver {

    fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {

        if frame.input.is_key_pressed(KeyCode::Enter) {
            commands.clear();            
        }

        Ok(())

    }

}