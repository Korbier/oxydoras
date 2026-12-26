//! Le clavier et la souris.
//!
//! [`Input`] reçoit les événements de la fenêtre. Au début de chaque frame, `take_view` en tire une [`InputView`] : l'état des
//! entrées, figé jusqu'à la frame suivante. Le jeu ne lit que cette vue.
//!
//! ```
//! use oxydoras_core::input::{ElementState, Input, KeyCode};
//!
//! let mut input = Input::default();
//! input.key_event(KeyCode::Space, ElementState::Pressed); // en vrai, la boucle transmet les événements de la fenêtre
//!
//! let view = input.take_view();
//! assert!(view.is_key_pressed(KeyCode::Space)); // vient d'être enfoncée
//! assert!(view.is_key_down(KeyCode::Space));
//!
//! let view = input.take_view();
//! assert!(!view.is_key_pressed(KeyCode::Space)); // vrai pendant une seule frame
//! assert!(view.is_key_down(KeyCode::Space)); // toujours tenue
//! ```
//!
//! Une `KeyCode` désigne la place d'une touche, avec son nom sur un clavier américain : `KeyCode::KeyW` est le Z d'un clavier AZERTY.
//! Les touches de déplacement sont ainsi au même endroit sur tous les claviers.

mod button_set;
mod input_view;

pub use input_view::InputView;

// Le jeu n'a pas besoin de dépendre de winit pour nommer une touche.
pub use winit::event::{ElementState, MouseButton};
pub use winit::keyboard::KeyCode;

use winit::event::{DeviceEvent, MouseScrollDelta, WindowEvent};
use winit::keyboard::PhysicalKey;

/// Rassemble les événements reçus depuis la dernière vue.
#[derive(Debug, Default)]
pub struct Input {
    /// La vue en préparation.
    view: InputView,
}

impl Input {
    /// Une molette compte en lignes, un pavé tactile peut compter en pixels : une valeur courante pour passer de l'un à l'autre.
    const PIXELS_PER_LINE: f64 = 20.0;

    /// À appeler une fois par frame, après la réception des événements. Les appuis, les relâchements et les déplacements ne sont
    /// donnés que dans une seule vue.
    pub fn take_view(&mut self) -> InputView {
        let view = self.view.clone();
        self.view.start_next_frame();
        view
    }

    /// Transmet un événement de la fenêtre. Ceux qui ne concernent pas les entrées sont ignorés.
    pub fn window_event(&mut self, event: &WindowEvent) {
        match event {
            // En revenant dans la fenêtre, winit invente un appui pour chaque touche déjà tenue : le Tab de Alt+Tab, par exemple.
            WindowEvent::KeyboardInput { event, is_synthetic, .. } if !(*is_synthetic && event.state.is_pressed()) => {
                if let PhysicalKey::Code(key) = event.physical_key {
                    self.key_event(key, event.state);
                }
                if let (true, Some(text)) = (event.state.is_pressed(), &event.text) {
                    self.text_typed(text);
                }
            }
            WindowEvent::MouseInput { button, state, .. } => self.mouse_button_event(*button, *state),
            WindowEvent::MouseWheel { delta, .. } => match delta {
                MouseScrollDelta::LineDelta(x, y) => self.mouse_scrolled(f64::from(*x), f64::from(*y)),
                MouseScrollDelta::PixelDelta(pixels) => self.mouse_scrolled(pixels.x / Self::PIXELS_PER_LINE, pixels.y / Self::PIXELS_PER_LINE),
            },
            WindowEvent::CursorMoved { position, .. } => self.view.mouse_position = Some((position.x, position.y)),
            WindowEvent::CursorLeft { .. } => self.view.mouse_position = None,
            WindowEvent::Focused(false) => self.release_all(),
            _ => {}
        }
    }

    /// Transmet un événement d'un périphérique : le mouvement brut de la souris n'arrive que par là.
    pub fn device_event(&mut self, event: &DeviceEvent) {
        if let DeviceEvent::MouseMotion { delta: (x, y) } = event {
            self.mouse_moved(*x, *y);
        }
    }

    /// Le système répète l'appui d'une touche tenue : seul le premier compte.
    pub fn key_event(&mut self, key: KeyCode, state: ElementState) {
        self.view.keys.set(key as usize, state);
    }

    /// Effacer, Entrée ou Ctrl+C donnent aussi un caractère, invisible : il est ignoré, car ce sont des touches.
    pub fn text_typed(&mut self, text: &str) {
        self.view.text.extend(text.chars().filter(|character| !character.is_control()));
    }

    pub fn mouse_button_event(&mut self, button: MouseButton, state: ElementState) {
        self.view.mouse_buttons.set(InputView::mouse_button_index(button), state);
    }

    pub fn mouse_moved(&mut self, x: f64, y: f64) {
        self.view.mouse_delta.0 += x;
        self.view.mouse_delta.1 += y;
    }

    pub fn mouse_scrolled(&mut self, x: f64, y: f64) {
        self.view.scroll_delta.0 += x;
        self.view.scroll_delta.1 += y;
    }

    /// Relâche tout. Quand la fenêtre perd le focus, les vrais relâchements vont à une autre application : sans cela, une touche
    /// resterait coincée.
    pub fn release_all(&mut self) {
        self.view.keys.release_all();
        self.view.mouse_buttons.release_all();
    }
}
