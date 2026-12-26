use crate::game_state::game_state_command::GameStateCommand;
use crate::game_state::scene::command::scene_command::SceneCommand;

#[derive(Default)]
pub struct CommandQueues {
    pub state_commands: Vec<GameStateCommand>,
    pub scene_commands: Vec<SceneCommand>
}