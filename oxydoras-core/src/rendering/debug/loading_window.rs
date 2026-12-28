use dear_imgui_rs::{Condition, TableColumnFlags, TableColumnWidth, TableFlags, Ui};
use crate::rendering::asset::{LoadingAsset, LoadingReport, Priority};

/// Une fenêtre avec l'avancement du chargement en cours, et chaque ressource en route, la plus pressée en haut.
///
/// Le jeu envoie un [`loading_report`](crate::rendering::asset::Assets::loading_report) à chaque frame, par un
/// [`value_channel`](crate::rendering::debug::value_channel) :
///
/// ```
/// use oxydoras_core::rendering::asset::LoadingReport;
/// use oxydoras_core::rendering::debug::{Ui, ValueReader, loading_window};
/// use oxydoras_core::scene::SceneView;
///
/// fn panels(mut loading: ValueReader<LoadingReport>) -> impl FnMut(&Ui, &SceneView) {
///     move |ui, _view| loading_window(ui, loading.latest())
/// }
/// ```
pub fn loading_window(ui: &Ui, report: &LoadingReport) {
    ui.window("Chargement").position([20.0, 20.0], Condition::FirstUseEver).size([460.0, 300.0], Condition::FirstUseEver).build(|| {
        let progress = &report.progress;
        if progress.is_complete() {
            ui.text("Tout est prêt.");
            return;
        }
        ui.progress_bar(progress.fraction()).size([-1.0, 0.0]).build();
        ui.text(format!("{} sur {} ressources prêtes", progress.count - progress.remaining, progress.count));

        let Some(_table) = ui.begin_table_with_flags("ressources", 3, TableFlags::ROW_BG | TableFlags::BORDERS_INNER_V) else {
            return;
        };
        for (name, weight) in [("ressource", 2.0), ("priorité", 1.0), ("état", 2.0)] {
            ui.table_setup_column(name, TableColumnFlags::NONE, Some(TableColumnWidth::Stretch(weight)));
        }
        ui.table_headers_row();
        for LoadingAsset { name, state, priority } in &report.assets {
            ui.table_next_column();
            ui.text(name);
            ui.table_next_column();
            if let Some(priority) = priority {
                ui.text_colored(color(*priority), priority.to_string());
            }
            ui.table_next_column();
            ui.text(state.to_string());
        }
    });
}

/// Du plus chaud au plus froid.
fn color(priority: Priority) -> [f32; 4] {
    match priority {
        Priority::Urgent => [1.0, 0.35, 0.3, 1.0],
        Priority::High => [1.0, 0.7, 0.25, 1.0],
        Priority::Normal => [0.95, 0.95, 0.95, 1.0],
        Priority::Low => [0.5, 0.75, 1.0, 1.0],
        Priority::Background => [0.55, 0.55, 0.6, 1.0],
    }
}
