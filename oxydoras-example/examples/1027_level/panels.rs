use oxydoras_core::rendering::asset::{LoadingProgress, LoadingReport};
use oxydoras_core::rendering::debug::imgui::Condition;
use oxydoras_core::rendering::debug::{StatsPanel, Ui, ValueReader, loading_window};
use oxydoras_core::scene::SceneView;

/// Ce que le jeu dit aux panneaux, à chaque frame.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LevelReport {
    pub rooms: Vec<RoomReport>,
    pub loading: LoadingReport,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoomReport {
    pub name: &'static str,
    pub is_open: bool,
    /// `None` tant que le jeu n'a pas demandé cette pièce.
    pub progress: Option<LoadingProgress>,
}

/// Où en est chaque pièce, puis la file de chargement.
pub fn level_panels(mut reports: ValueReader<LevelReport>) -> impl FnMut(&Ui, &SceneView) {
    let mut stats = StatsPanel::default();

    move |ui, view| {
        stats.show(ui, view);
        let LevelReport { rooms, loading } = reports.latest();
        ui.window("Niveau").position([20.0, 340.0], Condition::FirstUseEver).size([460.0, 210.0], Condition::FirstUseEver).build(|| {
            for RoomReport { name, is_open, progress } in rooms {
                ui.text(format!("{name} : {}", if *is_open { "ouvert" } else { "fermé" }));
                match progress {
                    Some(progress) => ui.progress_bar(progress.fraction()).size([-1.0, 0.0]).overlay_text(format!("{} sur {}", progress.count - progress.remaining, progress.count)).build(),
                    None if *is_open => ui.text_disabled("le dessin demande ce qui manque, le plus proche d'abord"),
                    None => ui.text_disabled("rien n'est demandé"),
                };
            }
        });
        loading_window(ui, loading);
    }
}
