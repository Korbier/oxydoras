use std::sync::mpsc::Sender;

use oxydoras_core::{application::game_state::{FrameContext, GameState, GameStateCommands}, error::GameError, input::KeyCode};

use crate::states::game::Hud;

pub struct Pause {
    pub sender: Sender<Hud>,
    pub hud: Hud
}

impl GameState for Pause {

    fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {

        if frame.input.is_key_pressed(KeyCode::KeyP) || frame.input.is_key_pressed(KeyCode::Escape) {
            commands.pop();
        }

        Ok(())

    }

    fn update(&mut self, _step: std::time::Duration, _commands: &mut GameStateCommands) -> Result<(), GameError> {
        let _ = self.sender.send(self.hud);
        Ok(())
    }

}