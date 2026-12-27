use std::sync::mpsc::Sender;

use oxydoras_core::rendering::debug::{SceneInspector, Ui};
use oxydoras_core::scene::{SceneEdit, SceneView};

/// Ce que les panneaux peuvent demander au jeu.
pub enum LevelCommand {
    /// Écrit par l'inspecteur du moteur : le jeu ne fait que le transmettre à sa scène.
    EditScene(SceneEdit),
    SetGuiFocus(GuiFocus),
}

/// Ce dont l'interface se sert : au jeu de ne pas réagir en même temps.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GuiFocus {
    pub mouse: bool,
    pub keyboard: bool,
}

/// La fonction à donner à `GuiPass::new`.
pub fn panels(commands: Sender<LevelCommand>) -> impl FnMut(&Ui, &SceneView) {
    // Si le jeu ne lit plus le canal, c'est qu'il se ferme : l'erreur ne compte pas.
    let send = move |command| _ = commands.send(command);
    let mut focus = GuiFocus::default();
    let mut inspector = SceneInspector::default();

    move |ui, view| {
        let new_focus = GuiFocus { mouse: ui.io().want_capture_mouse(), keyboard: ui.io().want_capture_keyboard() };
        if new_focus != focus {
            focus = new_focus;
            send(LevelCommand::SetGuiFocus(focus));
        }

        if let Some(edit) = inspector.show(ui, view) {
            send(LevelCommand::EditScene(edit));
        }
    }
}
