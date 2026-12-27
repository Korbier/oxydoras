use dear_imgui_rs::input::MouseButton as GuiMouseButton;
use dear_imgui_rs::{Io, Key};
use crate::application::game_state::FrameContext;
use crate::input::{KeyCode, MouseButton};

/// Donne à Dear ImGui les entrées de la frame. Il ignore ce qui n'a pas changé.
pub(crate) fn send_input(io: &mut Io, frame: &FrameContext) {
    let input = &frame.input;
    // Il compte en points, et la souris en pixels. Cette valeur veut dire que la souris est ailleurs.
    let position = input.mouse_position().map_or([-f32::MAX; 2], |(x, y)| [x as f32 / frame.scale_factor, y as f32 / frame.scale_factor]);
    io.add_mouse_pos_event(position);
    for (button, gui_button) in MOUSE_BUTTONS {
        let changes = [input.is_mouse_button_pressed(button), input.is_mouse_button_released(button)];
        for down in events(input.is_mouse_button_down(button), changes) {
            io.add_mouse_button_event(gui_button, down);
        }
    }
    let (x, y) = input.scroll_delta();
    io.add_mouse_wheel_event([x as f32, y as f32]);

    // Les raccourcis, comme Ctrl+C, passent par ces touches-là, sans distinguer la gauche de la droite.
    let is_down = |left, right| input.is_key_down(left) || input.is_key_down(right);
    io.add_key_event(Key::ModCtrl, is_down(KeyCode::ControlLeft, KeyCode::ControlRight));
    io.add_key_event(Key::ModShift, is_down(KeyCode::ShiftLeft, KeyCode::ShiftRight));
    io.add_key_event(Key::ModAlt, is_down(KeyCode::AltLeft, KeyCode::AltRight));
    for &(key, gui_key) in KEYS {
        for down in events(input.is_key_down(key), [input.is_key_pressed(key), input.is_key_released(key)]) {
            io.add_key_event(gui_key, down);
        }
    }
    io.add_input_characters_utf8(input.text());
}

/// Ce qui est arrivé à une touche pendant la frame, dans l'ordre. Un appui bref donne deux événements.
fn events(is_down: bool, [pressed, released]: [bool; 2]) -> impl Iterator<Item = bool> {
    let first = if is_down { released } else { pressed };
    first.then_some(!is_down).into_iter().chain([is_down])
}

const MOUSE_BUTTONS: [(MouseButton, GuiMouseButton); 5] =
    [(MouseButton::Left, GuiMouseButton::Left), (MouseButton::Right, GuiMouseButton::Right), (MouseButton::Middle, GuiMouseButton::Middle), (MouseButton::Back, GuiMouseButton::Extra1), (MouseButton::Forward, GuiMouseButton::Extra2)];

/// Les touches utiles dans un panneau : se déplacer, corriger un texte, et les raccourcis. Les lettres tapées passent par `InputView::text`.
///
/// Une `KeyCode` est une place sur le clavier : en AZERTY, « tout sélectionner » est donc Ctrl+Q, et « annuler » Ctrl+W. Copier, couper et coller
/// sont à leur place.
const KEYS: &[(KeyCode, Key)] = &[
    (KeyCode::ArrowDown, Key::DownArrow),
    (KeyCode::ArrowLeft, Key::LeftArrow),
    (KeyCode::ArrowRight, Key::RightArrow),
    (KeyCode::ArrowUp, Key::UpArrow),
    (KeyCode::Home, Key::Home),
    (KeyCode::End, Key::End),
    (KeyCode::PageDown, Key::PageDown),
    (KeyCode::PageUp, Key::PageUp),
    (KeyCode::Backspace, Key::Backspace),
    (KeyCode::Delete, Key::Delete),
    (KeyCode::Insert, Key::Insert),
    (KeyCode::Tab, Key::Tab),
    (KeyCode::Space, Key::Space),
    (KeyCode::Enter, Key::Enter),
    (KeyCode::NumpadEnter, Key::KeypadEnter),
    (KeyCode::Escape, Key::Escape),
    (KeyCode::ControlLeft, Key::LeftCtrl),
    (KeyCode::ControlRight, Key::RightCtrl),
    (KeyCode::ShiftLeft, Key::LeftShift),
    (KeyCode::ShiftRight, Key::RightShift),
    (KeyCode::AltLeft, Key::LeftAlt),
    (KeyCode::AltRight, Key::RightAlt),
    (KeyCode::KeyA, Key::A),
    (KeyCode::KeyC, Key::C),
    (KeyCode::KeyV, Key::V),
    (KeyCode::KeyX, Key::X),
    (KeyCode::KeyY, Key::Y),
    (KeyCode::KeyZ, Key::Z),
];
