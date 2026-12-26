use crate::engine::services::input_service::KeyEvent;

/// Nombre de tokens de touche GLFW pris en charge par [`KeySet`] (`GLFW_KEY_LAST` vaut 348).
/// Une marge est gardée pour rester robuste si GLFW ajoute de nouveaux tokens dans le futur.
const KEY_SET_CAPACITY: usize = 350;

/// Ensemble de touches actuellement enfoncées, représenté par un tableau de booléens indexé
/// directement par le code de touche GLFW plutôt qu'un `HashSet<i32>`.
///
/// GLFW ne définit qu'un nombre fixe et petit de touches (`0..=GLFW_KEY_LAST`), ce qui rend un
/// tableau bien plus adapté qu'un `HashSet` : accès en O(1) sans hashing, pas d'allocation sur le
/// tas, et surtout `Copy` — ce qui permet de dupliquer l'état à chaque frame (`InputView::snapshot`,
/// `begin_frame`) par une simple copie de tableau au lieu d'un `HashSet::clone()` qui réalloue et
/// re-hash toutes les entrées à chaque frame.
#[derive(Clone, Copy)]
pub struct KeySet {
    keys: [bool; KEY_SET_CAPACITY],
}

impl KeySet {

    pub const fn new() -> Self {
        Self { keys: [false; KEY_SET_CAPACITY] }
    }

    pub fn insert(&mut self, key: i32,) {
        if let Some(index) = Self::index_of(key) {
            self.keys[index] = true;
        }
    }

    pub fn remove(&mut self, key: i32,) {
        if let Some(index) = Self::index_of(key) {
            self.keys[index] = false;
        }
    }

    pub fn contains(&self, key: i32,) -> bool {
        Self::index_of(key).is_some_and(|index| self.keys[index])
    }

    /// GLFW_KEY_UNKNOWN vaut -1 ; toute touche hors de `0..KEY_SET_CAPACITY` est ignorée plutôt
    /// que de paniquer, au cas où GLFW retournerait un token inattendu.
    fn index_of(key: i32,) -> Option<usize> {
        if key >= 0 && (key as usize) < KEY_SET_CAPACITY {
            Some(key as usize)
        } else {
            None
        }
    }

}

impl Default for KeySet {
    fn default() -> Self {
        Self::new()
    }
}

pub struct InputView {
    pub mouse_x: f64,
    pub mouse_y: f64,
    pub mouse_delta: (f64, f64),
    pub mouse_over: bool,
    pub previous_mouse_buttons: [bool; 5],
    pub current_mouse_buttons: [bool; 5],
    pub scroll_delta: (f64, f64),
    pub previous_keys: KeySet,
    pub current_keys: KeySet,
    pub key_events: Vec<KeyEvent>,
    pub char_events: Vec<char>,
}

impl InputView {

    pub fn is_key_down(&self, key: i32,) -> bool {
        self.current_keys.contains(key)
    }

    pub fn is_key_pressed(&self,key: i32,) -> bool {
        self.current_keys.contains(key) && !self.previous_keys.contains(key)
    }

    pub fn is_key_released(&self, key: i32,) -> bool {
        !self.current_keys.contains(key) && self.previous_keys.contains(key)
    }

    pub fn is_mouse_button_down(&self, button: usize,) -> bool {
        self.current_mouse_buttons[button]
    }

    pub fn is_mouse_button_pressed(&self, button: usize,) -> bool {
        self.current_mouse_buttons[button] && !self.previous_mouse_buttons[button]
    }

    pub fn is_mouse_button_released(&self, button: usize,) -> bool {
        !self.current_mouse_buttons[button] && self.previous_mouse_buttons[button]
    }


}