//! Les panneaux. Ils ne connaissent pas l'état du jeu : ils lisent la `SceneView`, et envoient des commandes.

use std::sync::mpsc::Sender;

use oxydoras_core::rendering::debug::Ui;
use oxydoras_core::rendering::debug::imgui::Condition;
use oxydoras_core::input::KeyCode;
use oxydoras_core::scene::{SceneView, ToneCurve, ToneMapping};

/// Tout ce que les panneaux peuvent demander au jeu.
pub enum GalleryCommand {
    SetToneMapping(ToneMapping),
    /// L'interface se sert de la souris ou du clavier : au jeu de ne pas réagir en même temps.
    SetGuiFocus(GuiFocus),
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GuiFocus {
    pub mouse: bool,
    pub keyboard: bool,
}

/// La fonction à donner à `GuiPass::new`. Ce qui ne concerne que l'interface, comme un panneau ouvert ou fermé, reste ici.
pub fn panels(commands: Sender<GalleryCommand>) -> impl FnMut(&Ui, &SceneView) {
    // Si le jeu ne lit plus le canal, c'est qu'il se ferme : l'erreur ne compte pas.
    let send = move |command| _ = commands.send(command);
    let mut show_gui = true;
    let mut show_demo = false;
    let mut focus = GuiFocus::default();

    move |ui, view| {
        let new_focus = GuiFocus { mouse: ui.io().want_capture_mouse(), keyboard: ui.io().want_capture_keyboard() };
        if new_focus != focus {
            focus = new_focus;
            send(GalleryCommand::SetGuiFocus(focus));
        }

        if view.frame.input.is_key_pressed(KeyCode::F1) {
            show_gui = !show_gui;
        }
        if !show_gui {
            return;
        }
        ui.window("Rendu").position([20.0, 20.0], Condition::FirstUseEver).size([330.0, 260.0], Condition::FirstUseEver).build(|| {
            ui.text(format!("{:.0} images par seconde", ui.io().framerate()));

            // Une copie : la vue ne se modifie pas.
            let mut tone_mapping = view.tone_mapping;
            ui.separator_with_text("Tone mapping");
            for curve in [ToneCurve::Neutral, ToneCurve::Aces, ToneCurve::Reinhard] {
                if ui.radio_button(format!("{curve:?}"), tone_mapping.curve == curve) {
                    tone_mapping.curve = curve;
                }
            }
            ui.slider("exposition", &mut tone_mapping.exposure, -4.0, 4.0);
            if ui.button("Réglages de départ") {
                tone_mapping = ToneMapping::default();
            }
            if tone_mapping != view.tone_mapping {
                send(GalleryCommand::SetToneMapping(tone_mapping));
            }

            ui.separator();
            ui.checkbox("Démo de Dear ImGui", &mut show_demo);
        });
        if show_demo {
            ui.show_demo_window(&mut show_demo);
        }
    }
}
