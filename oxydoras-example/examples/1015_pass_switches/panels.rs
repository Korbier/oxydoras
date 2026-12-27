use std::collections::BTreeSet;
use std::sync::mpsc::Sender;

use oxydoras_core::rendering::debug::{Ui, passes_window, stats_window};
use oxydoras_core::scene::SceneView;

/// Ce que les panneaux peuvent demander au jeu.
pub enum VillageCommand {
    SetDisabledPasses(BTreeSet<String>),
    /// La souris est sur un panneau : la caméra ne doit pas bouger.
    SetMouseOnPanel(bool),
}

/// La fonction à donner à `GuiPass::new`. Les deux fenêtres viennent du moteur.
pub fn panels(commands: Sender<VillageCommand>, pass_names: Vec<String>) -> impl FnMut(&Ui, &SceneView) {
    // Si le jeu ne lit plus le canal, c'est qu'il se ferme : l'erreur ne compte pas.
    let send = move |command| _ = commands.send(command);
    let mut mouse_on_panel = false;

    move |ui, view| {
        if ui.io().want_capture_mouse() != mouse_on_panel {
            mouse_on_panel = !mouse_on_panel;
            send(VillageCommand::SetMouseOnPanel(mouse_on_panel));
        }

        stats_window(ui, &view.frame.stats);
        if let Some(disabled) = passes_window(ui, view, &pass_names) {
            send(VillageCommand::SetDisabledPasses(disabled));
        }
    }
}
