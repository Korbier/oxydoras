use oxydoras_core::rendering::debug::imgui::Condition;
use oxydoras_core::rendering::debug::{CommandSender, StatsPanel, Ui};
use oxydoras_core::scene::SceneView;

use crate::effects::groups;

/// Ce que le panneau peut demander au jeu.
#[derive(Debug)]
pub enum EffectCommand {
    Show(&'static str, bool),
    ShowAll,
    HideAll,
    /// L'interface se sert de la souris ou du clavier : au jeu de ne pas réagir en même temps.
    SetGuiFocus(bool),
}

/// La fonction à donner à `GuiPass::new` : une case par effet.
pub fn panels(commands: CommandSender<EffectCommand>) -> impl FnMut(&Ui, &SceneView) {
    let mut focus = false;
    let mut stats = StatsPanel::default();

    move |ui, view| {
        stats.show(ui, view);
        let new_focus = ui.io().want_capture_mouse() || ui.io().want_capture_keyboard();
        if new_focus != focus {
            focus = new_focus;
            commands.send(EffectCommand::SetGuiFocus(focus));
        }

        ui.window("Effets").position([20.0, 20.0], Condition::FirstUseEver).size([320.0, 680.0], Condition::FirstUseEver).build(|| {
            if ui.button("Tout afficher") {
                commands.send(EffectCommand::ShowAll);
            }
            ui.same_line();
            if ui.button("Tout cacher") {
                commands.send(EffectCommand::HideAll);
            }

            for (title, effects) in groups() {
                ui.separator_with_text(title);
                for (name, _) in *effects {
                    // La vue dit ce qui est coupé : la case suit donc aussi les touches.
                    let mut is_shown = !view.disabled_passes.contains(*name);
                    if ui.checkbox(name, &mut is_shown) {
                        commands.send(EffectCommand::Show(name, is_shown));
                    }
                    if is_shown && let Some(time) = view.frame.stats.gpu.iter().find(|time| time.name == *name) {
                        ui.same_line_with_pos(220.0);
                        ui.text_disabled(format!("{:.2} ms", time.average.as_secs_f64() * 1000.0));
                    }
                }
            }
        });
    }
}
