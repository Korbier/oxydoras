use std::rc::Rc;

use oxydoras_core::{
    application::game_state::{FrameContext, GameState, GameStateCommands},
    audio::Audio,
    error::GameError,
    input::KeyCode,
    rendering::{asset::Assets, debug::ValueSender},
};

use crate::states::game::{Game, Hud};

pub struct GameOver {
    pub assets: Assets,
    pub hud: ValueSender<Hud>,
    pub audio: Rc<Audio>,
}

impl GameState for GameOver {
    fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
        if frame.input.is_key_pressed(KeyCode::Enter) {
            commands.clear();
            commands.push(Box::new(Game::new(self.assets.clone(), self.hud.clone(), self.audio.clone())));
        }

        if frame.input.is_key_pressed(KeyCode::Escape) {
            commands.clear();
        }

        Ok(())
    }
}
