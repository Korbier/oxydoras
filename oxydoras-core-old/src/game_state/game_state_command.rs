use crate::game_state::game_state::GameState;

pub enum GameStateCommand {
    Push(Box<dyn GameState>),
    Pop,
    Clear,
}
