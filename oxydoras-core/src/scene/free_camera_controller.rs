use std::time::Duration;
use glam::Vec3;
use crate::input::{InputView, KeyCode, MouseButton};
use crate::scene::{CameraId, Cameras};

/// Déplace une caméra librement, comme dans un éditeur.
///
/// Il est affecté à une caméra, principale ou non. Avec plusieurs contrôleurs, seuls bougent ceux dont `update` est appelée.
///
/// ```
/// use oxydoras_core::scene::{Cameras, FreeCameraController};
///
/// let cameras = Cameras::default();
/// let controller = FreeCameraController { speed: 10.0, ..FreeCameraController::new(cameras.main_id()) };
/// ```
///
/// | Commande | Effet |
/// | --- | --- |
/// | ZQSD (WASD sur un clavier QWERTY) ou les flèches | Avancer, reculer, aller de côté |
/// | Page précédente, page suivante | Monter, descendre |
/// | Souris, bouton droit tenu | Tourner |
///
/// À appeler dans [`GameState::input`](crate::application::game_state::GameState::input), donc à chaque image. La caméra est alors toujours à jour :
/// ne pas l'interpoler entre deux pas de simulation, elle prendrait du retard.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FreeCameraController {
    /// La caméra déplacée. Peut changer en cours de route.
    pub camera: CameraId,

    /// En mètres par seconde.
    pub speed: f32,

    /// En radians pour chaque point de déplacement de la souris.
    pub sensitivity: f32,

    /// Pousser la souris vers l'avant fait regarder vers le bas.
    pub invert_y: bool,
}

impl FreeCameraController {
    pub fn new(camera: CameraId) -> Self {
        Self { camera, speed: 5.0, sensitivity: 0.003, invert_y: false }
    }

    /// `elapsed` est le temps écoulé depuis la frame précédente. Sans effet si la caméra a été enlevée.
    pub fn update(&self, cameras: &mut Cameras, input: &InputView, elapsed: Duration) {
        let Some(camera) = cameras.get_mut(self.camera) else { return };

        // Tourner d'abord : le déplacement suit la nouvelle direction.
        if input.is_mouse_button_down(MouseButton::Right) {
            let (x, y) = input.mouse_delta();
            let y = if self.invert_y { -y } else { y };
            // La souris donne déjà une distance : pas de durée ici.
            camera.rotate(-x as f32 * self.sensitivity, -y as f32 * self.sensitivity);
        }

        // Les touches sont désignées par leur place, avec les noms du clavier QWERTY : `KeyW` est le Z d'un clavier AZERTY.
        let axis = |positive: [KeyCode; 2], negative: [KeyCode; 2]| {
            let down = |keys: [KeyCode; 2]| keys.iter().any(|key| input.is_key_down(*key)) as i32 as f32;
            down(positive) - down(negative)
        };
        let forward = axis([KeyCode::KeyW, KeyCode::ArrowUp], [KeyCode::KeyS, KeyCode::ArrowDown]);
        let right = axis([KeyCode::KeyD, KeyCode::ArrowRight], [KeyCode::KeyA, KeyCode::ArrowLeft]);
        let up = axis([KeyCode::PageUp; 2], [KeyCode::PageDown; 2]);

        // Sans normaliser, aller en diagonale serait plus rapide.
        let direction = (camera.forward() * forward + camera.right() * right + Vec3::Y * up).normalize_or_zero();
        camera.position += direction * self.speed * elapsed.as_secs_f32();
    }
}
