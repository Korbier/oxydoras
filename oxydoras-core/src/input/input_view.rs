use winit::event::MouseButton;
use winit::keyboard::KeyCode;
use super::button_set::ButtonSet;

/// De la place pour toutes les touches de winit, avec une marge pour ses prochaines versions.
const KEY_COUNT: usize = 256;
const MOUSE_BUTTON_COUNT: usize = 5;

// `F35` est la dernière touche de la liste de winit.
const _: () = assert!((KeyCode::F35 as usize) < KEY_COUNT);

/// Les entrées telles que le jeu les voit pendant une frame : elles ne changent pas en cours de route.
///
/// À lire une fois par frame, pas dans une mise à jour à pas fixe : celle-ci tourne zéro, une ou plusieurs fois par frame, et
/// raterait un appui ou le verrait deux fois.
#[derive(Debug, Clone, Default)]
pub struct InputView {
    pub(super) keys: ButtonSet<KEY_COUNT>,
    pub(super) mouse_buttons: ButtonSet<MOUSE_BUTTON_COUNT>,
    pub(super) mouse_position: Option<(f64, f64)>,
    pub(super) mouse_delta: (f64, f64),
    pub(super) scroll_delta: (f64, f64),
    pub(super) text: String,
}

impl InputView {
    /// La touche est tenue à la fin de la frame.
    pub fn is_key_down(&self, key: KeyCode) -> bool {
        self.keys.is_down(key as usize)
    }

    /// La touche a été enfoncée pendant cette frame, même si elle est déjà relâchée.
    pub fn is_key_pressed(&self, key: KeyCode) -> bool {
        self.keys.is_pressed(key as usize)
    }

    /// La touche a été relâchée pendant cette frame.
    pub fn is_key_released(&self, key: KeyCode) -> bool {
        self.keys.is_released(key as usize)
    }

    pub fn is_mouse_button_down(&self, button: MouseButton) -> bool {
        self.mouse_buttons.is_down(Self::mouse_button_index(button))
    }

    pub fn is_mouse_button_pressed(&self, button: MouseButton) -> bool {
        self.mouse_buttons.is_pressed(Self::mouse_button_index(button))
    }

    pub fn is_mouse_button_released(&self, button: MouseButton) -> bool {
        self.mouse_buttons.is_released(Self::mouse_button_index(button))
    }

    /// Le curseur, en pixels depuis le coin en haut à gauche de la fenêtre. `None` s'il est ailleurs. Pour cliquer dans une interface.
    pub fn mouse_position(&self) -> Option<(f64, f64)> {
        self.mouse_position
    }

    /// Le mouvement de la souris pendant la frame, sans l'accélération du système ni l'arrêt au bord de l'écran. Pour tourner une
    /// caméra. C'est déjà une distance : ne pas la multiplier par la durée de la frame.
    pub fn mouse_delta(&self) -> (f64, f64) {
        self.mouse_delta
    }

    /// La molette, en lignes : `y` est positif quand elle tourne vers l'avant.
    pub fn scroll_delta(&self) -> (f64, f64) {
        self.scroll_delta
    }

    /// Le texte tapé pendant la frame, selon le clavier du joueur : accents, majuscules et répétitions compris. Pour remplir un champ. Pour une
    /// commande du jeu, lire plutôt les touches.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Garde ce qui dure (touches tenues, position du curseur) et oublie ce qui vient d'arriver.
    pub(super) fn start_next_frame(&mut self) {
        self.keys.start_next_frame();
        self.mouse_buttons.start_next_frame();
        self.mouse_delta = (0.0, 0.0);
        self.scroll_delta = (0.0, 0.0);
        self.text.clear();
    }

    /// Un bouton de plus que les cinq habituels donne un numéro hors du tableau, que `ButtonSet` ignore.
    pub(super) fn mouse_button_index(button: MouseButton) -> usize {
        match button {
            MouseButton::Left => 0,
            MouseButton::Right => 1,
            MouseButton::Middle => 2,
            MouseButton::Back => 3,
            MouseButton::Forward => 4,
            MouseButton::Other(_) => usize::MAX,
        }
    }
}
