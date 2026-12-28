use std::rc::Rc;

use oxydoras_core::{
    application::game_state::{FrameContext, GameState, GameStateCommands},
    audio::Audio,
    error::GameError,
    input::KeyCode,
    rendering::debug::ValueSender,
};

use crate::states::game::Hud;

pub struct Pause {
    pub sender: ValueSender<Hud>,
    pub hud: Hud,
    pub audio: Rc<Audio>,
}

impl GameState for Pause {
    fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
        if frame.input.is_key_pressed(KeyCode::KeyP) || frame.input.is_key_pressed(KeyCode::Escape) {
            commands.pop();
        }

        Ok(())
    }

    fn on_enter(&mut self) -> Result<(), GameError> {
        self.audio.set_volume(0.3);
        self.sender.send(self.hud);
        Ok(())
    }

    fn on_exit(&mut self) -> Result<(), GameError> {
        self.audio.set_volume(1.0);
        Ok(())
    }
}
