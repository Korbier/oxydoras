//! Exemple : lire le clavier et la souris, une frame après l'autre.
//!
//! Il n'y a pas de fenêtre : le test envoie lui-même les événements, et chaque `take_view` commence une frame.

use oxydoras_core::input::{ElementState, Input, KeyCode, MouseButton};
use winit::dpi::PhysicalPosition;
use winit::event::{DeviceEvent, DeviceId, MouseScrollDelta, TouchPhase, WindowEvent};

fn press(input: &mut Input, key: KeyCode) {
    input.key_event(key, ElementState::Pressed);
}

fn release(input: &mut Input, key: KeyCode) {
    input.key_event(key, ElementState::Released);
}

#[test]
fn follows_a_key() {
    let mut input = Input::default();

    press(&mut input, KeyCode::Space);
    let view = input.take_view();
    assert!(view.is_key_pressed(KeyCode::Space) && view.is_key_down(KeyCode::Space) && !view.is_key_released(KeyCode::Space));
    assert!(!view.is_key_down(KeyCode::Enter));

    // Rien de nouveau : la touche est toujours tenue, mais l'appui est passé.
    let view = input.take_view();
    assert!(!view.is_key_pressed(KeyCode::Space) && view.is_key_down(KeyCode::Space));

    release(&mut input, KeyCode::Space);
    let view = input.take_view();
    assert!(view.is_key_released(KeyCode::Space) && !view.is_key_down(KeyCode::Space));
    assert!(!input.take_view().is_key_released(KeyCode::Space));
}

#[test]
fn sees_a_brief_press() {
    // Enfoncée et relâchée dans la même frame, par exemple pendant un chargement.
    let mut input = Input::default();
    press(&mut input, KeyCode::Space);
    release(&mut input, KeyCode::Space);

    let view = input.take_view();
    assert!(view.is_key_pressed(KeyCode::Space) && view.is_key_released(KeyCode::Space));
    assert!(!view.is_key_down(KeyCode::Space));
}

#[test]
fn ignores_repeated_presses() {
    let mut input = Input::default();
    press(&mut input, KeyCode::KeyW);
    input.take_view();

    press(&mut input, KeyCode::KeyW);
    assert!(!input.take_view().is_key_pressed(KeyCode::KeyW));
}

#[test]
fn does_not_change_a_view_already_taken() {
    let mut input = Input::default();
    let view = input.take_view();
    press(&mut input, KeyCode::Space);
    assert!(!view.is_key_down(KeyCode::Space));
}

#[test]
fn releases_everything_when_the_window_loses_the_focus() {
    let mut input = Input::default();
    press(&mut input, KeyCode::AltLeft);
    input.mouse_button_event(MouseButton::Left, ElementState::Pressed);
    input.take_view();

    input.window_event(&WindowEvent::Focused(false));
    let view = input.take_view();
    assert!(view.is_key_released(KeyCode::AltLeft) && !view.is_key_down(KeyCode::AltLeft));
    assert!(view.is_mouse_button_released(MouseButton::Left) && !view.is_mouse_button_down(MouseButton::Left));
}

#[test]
fn reads_the_mouse_buttons() {
    let mut input = Input::default();
    for button in [MouseButton::Right, MouseButton::Other(42)] {
        input.window_event(&WindowEvent::MouseInput { device_id: DeviceId::dummy(), state: ElementState::Pressed, button });
    }

    let view = input.take_view();
    assert!(view.is_mouse_button_pressed(MouseButton::Right) && view.is_mouse_button_down(MouseButton::Right));
    assert!(!view.is_mouse_button_down(MouseButton::Left));
    assert!(!view.is_mouse_button_down(MouseButton::Other(42))); // seuls les cinq boutons habituels sont suivis
}

#[test]
fn adds_up_the_mouse_motion_of_the_frame() {
    let mut input = Input::default();
    input.device_event(&DeviceEvent::MouseMotion { delta: (10.0, -2.0) });
    input.device_event(&DeviceEvent::MouseMotion { delta: (5.0, 1.0) });

    // Tout de suite, pas à la frame suivante, et une seule fois.
    assert_eq!(input.take_view().mouse_delta(), (15.0, -1.0));
    assert_eq!(input.take_view().mouse_delta(), (0.0, 0.0));
}

#[test]
fn does_not_jump_when_the_cursor_comes_back() {
    let mut input = Input::default();
    let device_id = DeviceId::dummy();
    input.window_event(&WindowEvent::CursorMoved { device_id, position: PhysicalPosition::new(10.0, 100.0) });
    assert_eq!(input.take_view().mouse_position(), Some((10.0, 100.0)));
    assert_eq!(input.take_view().mouse_position(), Some((10.0, 100.0))); // immobile, elle ne change pas

    input.window_event(&WindowEvent::CursorLeft { device_id });
    assert_eq!(input.take_view().mouse_position(), None);

    // Le curseur revient de l'autre côté : sa position change, sans compter comme un mouvement de la souris.
    input.window_event(&WindowEvent::CursorMoved { device_id, position: PhysicalPosition::new(900.0, 100.0) });
    let view = input.take_view();
    assert_eq!(view.mouse_position(), Some((900.0, 100.0)));
    assert_eq!(view.mouse_delta(), (0.0, 0.0));
}

#[test]
fn adds_up_the_wheel() {
    let mut input = Input::default();
    for delta in [MouseScrollDelta::LineDelta(0.0, 1.0), MouseScrollDelta::PixelDelta(PhysicalPosition::new(0.0, 40.0))] {
        input.window_event(&WindowEvent::MouseWheel { device_id: DeviceId::dummy(), delta, phase: TouchPhase::Moved });
    }
    assert_eq!(input.take_view().scroll_delta(), (0.0, 3.0));
    assert_eq!(input.take_view().scroll_delta(), (0.0, 0.0));
}

#[test]
fn keeps_the_typed_text_of_the_frame() {
    let mut input = Input::default();
    for text in ["é", "à", "\r", "\u{8}"] {
        input.text_typed(text);
    }
    assert_eq!(input.take_view().text(), "éà"); // Entrée et Effacer sont des touches
    assert_eq!(input.take_view().text(), "");
}
