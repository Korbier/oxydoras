use std::collections::BTreeSet;
use dear_imgui_rs::{Condition, Ui};
use crate::scene::SceneView;

/// Une fenêtre avec une case par passe du render graph, pour la couper ou la remettre, et le temps qu'elle prend sur le GPU.
///
/// `names` vient de [`RenderGraph::pass_names`](crate::rendering::graph::RenderGraph::pass_names). Quand le joueur change une case, renvoie les
/// passes à couper. Elles repartent par le canal du jeu, et son état les met dans [`SceneView::disabled_passes`] :
///
/// ```
/// use std::collections::BTreeSet;
/// use oxydoras_core::rendering::debug::{CommandSender, Ui, passes_window};
/// use oxydoras_core::scene::SceneView;
///
/// #[derive(Debug)]
/// enum LevelCommand {
///     SetDisabledPasses(BTreeSet<String>),
/// }
///
/// fn panels(commands: CommandSender<LevelCommand>, pass_names: Vec<String>) -> impl FnMut(&Ui, &SceneView) {
///     move |ui, view| {
///         if let Some(disabled) = passes_window(ui, view, &pass_names) {
///             commands.send(LevelCommand::SetDisabledPasses(disabled));
///         }
///     }
/// }
/// ```
pub fn passes_window(ui: &Ui, view: &SceneView, names: &[String]) -> Option<BTreeSet<String>> {
    let window = ui.window("Render graph").position([20.0, 460.0], Condition::FirstUseEver).size([300.0, 160.0], Condition::FirstUseEver);
    window.build(|| {
        let mut change = None;
        for name in names {
            let mut enabled = !view.disabled_passes.contains(name);
            if ui.checkbox(name, &mut enabled) {
                let mut disabled = view.disabled_passes.clone();
                if enabled {
                    disabled.remove(name);
                } else {
                    disabled.insert(name.clone());
                }
                change = Some(disabled);
            }
            if let Some(time) = view.frame.stats.gpu.iter().find(|time| time.name == *name) {
                ui.same_line_with_pos(200.0);
                ui.text_disabled(format!("{:.2} ms", time.average.as_secs_f64() * 1000.0));
            }
        }
        change
    })?
}
