use std::sync::mpsc::Sender;

use oxydoras_core::rendering::debug::imgui::Condition;
use oxydoras_core::rendering::debug::{Ui, stats_window};
use oxydoras_core::scene::SceneView;

/// Ce que les panneaux peuvent demander au jeu.
pub enum CrowdCommand {
    SetBallCount(usize),
    /// La souris est sur un panneau : la caméra ne doit pas bouger.
    SetMouseOnPanel(bool),
}

const MAX_BALL_COUNT: usize = 20_000;

/// La fonction à donner à `GuiPass::new`.
pub fn panels(commands: Sender<CrowdCommand>) -> impl FnMut(&Ui, &SceneView) {
    // Si le jeu ne lit plus le canal, c'est qu'il se ferme : l'erreur ne compte pas.
    let send = move |command| _ = commands.send(command);
    let mut mouse_on_panel = false;

    move |ui, view| {
        if ui.io().want_capture_mouse() != mouse_on_panel {
            mouse_on_panel = !mouse_on_panel;
            send(CrowdCommand::SetMouseOnPanel(mouse_on_panel));
        }

        // La fenêtre du moteur, avec toutes les mesures.
        stats_window(ui, &view.frame.stats);

        ui.window("Foule").position([420.0, 20.0], Condition::FirstUseEver).size([330.0, 70.0], Condition::FirstUseEver).build(|| {
            // Le sol est le seul autre objet.
            let mut ball_count = view.objects.len().saturating_sub(1);
            if ui.slider("boules", &mut ball_count, 0, MAX_BALL_COUNT) {
                send(CrowdCommand::SetBallCount(ball_count.min(MAX_BALL_COUNT)));
            }
        });
    }
}
