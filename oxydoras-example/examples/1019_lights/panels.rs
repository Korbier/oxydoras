use oxydoras_core::rendering::debug::imgui::Condition;
use oxydoras_core::rendering::debug::{CommandSender, StatsPanel, Ui};
use oxydoras_core::scene::SceneView;

/// L'intensité de chaque lumière. 0 l'éteint.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LightSettings {
    pub ambient: f32,
    pub sun: f32,
    pub bulbs: f32,
    pub headlight: f32,
    /// Entre l'axe et le bord du cône, en degrés.
    pub headlight_angle: f32,
}

impl Default for LightSettings {
    fn default() -> Self {
        Self { ambient: 0.03, sun: 0.6, bulbs: 8.0, headlight: 25.0, headlight_angle: 18.0 }
    }
}

/// Ce que les panneaux peuvent demander au jeu.
#[derive(Debug)]
pub enum WorkshopCommand {
    SetLights(LightSettings),
    /// L'interface se sert de la souris ou du clavier : au jeu de ne pas réagir en même temps.
    SetGuiFocus(bool),
}

/// La fonction à donner à `GuiPass::new`.
pub fn panels(commands: CommandSender<WorkshopCommand>) -> impl FnMut(&Ui, &SceneView) {
    // Le jeu part des mêmes valeurs, et seul ce panneau les change.
    let mut settings = LightSettings::default();
    let mut focus = false;
    let mut stats = StatsPanel::default();

    move |ui, view| {
        stats.show(ui, view);
        let new_focus = ui.io().want_capture_mouse() || ui.io().want_capture_keyboard();
        if new_focus != focus {
            focus = new_focus;
            commands.send(WorkshopCommand::SetGuiFocus(focus));
        }

        ui.window("Lumières").position([20.0, 20.0], Condition::FirstUseEver).size([360.0, 230.0], Condition::FirstUseEver).build(|| {
            let before = settings;
            ui.slider("ambiante", &mut settings.ambient, 0.0, 0.3);
            ui.slider("soleil", &mut settings.sun, 0.0, 3.0);
            ui.slider("ampoules", &mut settings.bulbs, 0.0, 30.0);
            ui.slider("phare", &mut settings.headlight, 0.0, 100.0);
            ui.slider("angle du phare", &mut settings.headlight_angle, 2.0, 60.0);
            if ui.button("Tout éteindre") {
                settings = LightSettings { ambient: 0.0, sun: 0.0, bulbs: 0.0, headlight: 0.0, ..settings };
            }
            ui.same_line();
            if ui.button("Comme au départ") {
                settings = LightSettings::default();
            }
            if settings != before {
                commands.send(WorkshopCommand::SetLights(settings));
            }
            ui.text(format!("{} lumières envoyées au GPU", view.lights.len()));
        });
    }
}
