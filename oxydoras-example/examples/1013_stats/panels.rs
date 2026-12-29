use oxydoras_core::rendering::debug::imgui::Condition;
use oxydoras_core::rendering::debug::{CommandSender, StatsPanel, Ui};
use oxydoras_core::scene::SceneView;

/// Ce que les panneaux peuvent demander au jeu.
#[derive(Debug)]
pub enum CrowdCommand {
    SetBallCount(usize),
    /// La souris est sur un panneau : la caméra ne doit pas bouger.
    SetMouseOnPanel(bool),
}

const MAX_BALL_COUNT: usize = 20_000;

/// La fonction à donner à `GuiPass::new`.
pub fn panels(commands: CommandSender<CrowdCommand>) -> impl FnMut(&Ui, &SceneView) {
    let mut mouse_on_panel = false;
    let mut stats = StatsPanel::opened();

    move |ui, view| {
        if ui.io().want_capture_mouse() != mouse_on_panel {
            mouse_on_panel = !mouse_on_panel;
            commands.send(CrowdCommand::SetMouseOnPanel(mouse_on_panel));
        }

        // La fenêtre du moteur, avec toutes les mesures.
        stats.show(ui, view);

        ui.window("Foule").position([20.0, 20.0], Condition::FirstUseEver).size([330.0, 70.0], Condition::FirstUseEver).build(|| {
            // Le sol est le seul autre objet.
            let mut ball_count = view.objects.len().saturating_sub(1);
            if ui.slider("boules", &mut ball_count, 0, MAX_BALL_COUNT) {
                commands.send(CrowdCommand::SetBallCount(ball_count.min(MAX_BALL_COUNT)));
            }
        });
    }
}
