use winit::event::ElementState;

/// L'état de `N` touches ou boutons, rangés par numéro.
///
/// Ils sont peu nombreux et leur numéro est petit : des tableaux évitent les allocations et les calculs d'un `HashSet`, alors que
/// l'état est copié à chaque frame. Un numéro trop grand est ignoré.
#[derive(Debug, Clone, Copy)]
pub(super) struct ButtonSet<const N: usize> {
    down: [bool; N],
    /// Enfoncés depuis la dernière vue. Gardés à part de `down` : un appui bref commence et finit dans la même frame.
    pressed: [bool; N],
    released: [bool; N],
}

// Écrit à la main : la bibliothèque standard ne fournit pas `Default` pour un tableau de taille quelconque.
impl<const N: usize> Default for ButtonSet<N> {
    fn default() -> Self {
        Self { down: [false; N], pressed: [false; N], released: [false; N] }
    }
}

impl<const N: usize> ButtonSet<N> {
    pub(super) fn set(&mut self, index: usize, state: ElementState) {
        let Some(down) = self.down.get_mut(index) else { return };
        let is_pressed = state.is_pressed();
        if *down == is_pressed {
            return; // répétition d'une touche tenue, ou relâchement d'une touche enfoncée ailleurs
        }
        *down = is_pressed;
        if is_pressed {
            self.pressed[index] = true;
        } else {
            self.released[index] = true;
        }
    }

    pub(super) fn release_all(&mut self) {
        for index in 0..N {
            self.set(index, ElementState::Released);
        }
    }

    pub(super) fn start_next_frame(&mut self) {
        self.pressed = [false; N];
        self.released = [false; N];
    }

    pub(super) fn is_down(&self, index: usize) -> bool {
        self.down.get(index).copied().unwrap_or(false)
    }

    pub(super) fn is_pressed(&self, index: usize) -> bool {
        self.pressed.get(index).copied().unwrap_or(false)
    }

    pub(super) fn is_released(&self, index: usize) -> bool {
        self.released.get(index).copied().unwrap_or(false)
    }
}
