use crate::application::game_state::GameState;

pub(super) enum GameStateCommand {
    Push(Box<dyn GameState>),
    Pop,
    Clear,
}

/// Les changements d'état demandés par les états eux-mêmes.
///
/// Un état ne peut pas modifier la pile pendant qu'elle est parcourue. Ses demandes sont appliquées dans l'ordre, juste après
/// `input`, et après chaque pas d'`update`.
#[derive(Default)]
pub struct GameStateCommands {
    pub(super) commands: Vec<GameStateCommand>,
}

impl GameStateCommands {
    /// Pose un état sur la pile. Pour remplacer l'état du dessus : `pop`, puis `push`.
    pub fn push(&mut self, state: Box<dyn GameState>) {
        self.commands.push(GameStateCommand::Push(state));
    }

    /// Enlève l'état du dessus, même si la demande vient d'un état plus bas.
    pub fn pop(&mut self) {
        self.commands.push(GameStateCommand::Pop);
    }

    /// Enlève tous les états. Le jeu s'arrête quand la pile est vide.
    pub fn clear(&mut self) {
        self.commands.push(GameStateCommand::Clear);
    }
}
