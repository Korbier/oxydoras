use std::collections::BTreeSet;

use oxydoras_core::rendering::debug::{CommandSender, StatsPanel, Ui, passes_window};
use oxydoras_core::scene::SceneView;

/// Ce que les panneaux peuvent demander au jeu.
#[derive(Debug)]
pub enum VillageCommand {
    SetDisabledPasses(BTreeSet<String>),
    /// La souris est sur un panneau : la caméra ne doit pas bouger.
    SetMouseOnPanel(bool),
}

/// La fonction à donner à `GuiPass::new`. Les deux fenêtres viennent du moteur.
pub fn panels(commands: CommandSender<VillageCommand>, pass_names: Vec<String>) -> impl FnMut(&Ui, &SceneView) {
    let mut mouse_on_panel = false;
    let mut stats = StatsPanel::opened();

    move |ui, view| {
        if ui.io().want_capture_mouse() != mouse_on_panel {
            mouse_on_panel = !mouse_on_panel;
            commands.send(VillageCommand::SetMouseOnPanel(mouse_on_panel));
        }

        stats.show(ui, view);
        if let Some(disabled) = passes_window(ui, view, &pass_names) {
            commands.send(VillageCommand::SetDisabledPasses(disabled));
        }
    }
}
