//! Exemple : montrer la même scène sous plusieurs angles.
//!
//! Une scène a toujours une caméra principale. Les autres s'ajoutent, et chaque contrôleur est affecté à l'une d'elles.

use std::time::Duration;

use oxydoras_core::error::{CoreError, GameError};
use oxydoras_core::application::game_state::{FrameContext, GameState, GameStateCommands, GameStateManager};
use oxydoras_core::glam::Vec3;
use oxydoras_core::input::{ElementState, Input, KeyCode};
use oxydoras_core::scene::{Camera, CameraId, Cameras, FreeCameraController, SceneView};

const SECOND: Duration = Duration::from_secs(1);

/// Une frame d'une seconde, pendant laquelle le joueur appuie sur ces touches.
fn frame(keys: &[KeyCode]) -> FrameContext {
    let mut input = Input::default();
    for key in keys {
        input.key_event(*key, ElementState::Pressed);
    }
    FrameContext { elapsed: SECOND, input: input.take_view(), ..Default::default() }
}

/// Une course vue par le pilote et depuis un drone. Tab passe de l'un à l'autre, et les touches déplacent celui qu'on regarde.
struct Race {
    cameras: Cameras,
    driver: FreeCameraController,
    drone: FreeCameraController,
}

impl Race {
    fn new() -> Self {
        let mut cameras = Cameras::new(Camera::new(Vec3::Y));
        let driver = FreeCameraController { speed: 1.0, ..FreeCameraController::new(cameras.main_id()) };
        let drone = FreeCameraController { speed: 10.0, ..FreeCameraController::new(cameras.add(Camera::new(Vec3::Y * 50.0))) };
        Self { cameras, driver, drone }
    }
}

impl GameState for Race {
    fn input(&mut self, frame: &FrameContext, _: &mut GameStateCommands) -> Result<(), GameError> {
        let (current, other) = if self.cameras.main_id() == self.driver.camera {
            (self.driver, self.drone)
        } else {
            (self.drone, self.driver)
        };
        current.update(&mut self.cameras, &frame.input, frame.elapsed);
        if frame.input.is_key_pressed(KeyCode::Tab) {
            self.cameras.set_main(other.camera);
        }
        Ok(())
    }

    fn build_view(&mut self, _: f32, view: &mut SceneView) -> Result<(), GameError> {
        view.cameras = self.cameras.clone();
        Ok(())
    }
}

#[test]
fn shows_the_same_scene_from_several_cameras() -> Result<(), CoreError> {
    let race = Race::new();
    let (driver, drone) = (race.driver.camera, race.drone.camera);
    let mut states = GameStateManager::new(Box::new(race))?;

    // Le rendu reçoit toutes les caméras, et sait laquelle est la principale.
    states.input(&frame(&[KeyCode::KeyD, KeyCode::Tab]))?;
    let view = states.build_view(0.0)?;
    assert_eq!(view.cameras.iter().map(|(id, camera)| (id, camera.position)).collect::<Vec<_>>(), [(driver, Vec3::new(1.0, 1.0, 0.0)), (drone, Vec3::new(0.0, 50.0, 0.0))]);
    assert_eq!(view.cameras.main_id(), drone);

    // Le contrôleur du drone ne déplace que le drone.
    states.input(&frame(&[KeyCode::KeyD]))?;
    let view = states.build_view(0.0)?;
    assert_eq!(view.cameras.main().position, Vec3::new(10.0, 50.0, 0.0));
    assert_eq!(view.cameras.get(driver).unwrap().position, Vec3::new(1.0, 1.0, 0.0));
    Ok(())
}

#[test]
fn starts_with_a_main_camera() {
    let mut cameras = Cameras::default();
    assert_eq!(cameras.iter().count(), 1);
    cameras.main_mut().position = Vec3::X;
    assert_eq!(cameras.get(cameras.main_id()), Some(&Camera::new(Vec3::X)));
}

#[test]
fn always_keeps_a_main_camera() {
    let mut cameras = Cameras::default();
    let first = cameras.main_id();
    let second = cameras.add(Camera::new(Vec3::Y));
    assert_eq!(cameras.main_id(), first, "ajouter une caméra ne change pas la principale");

    // Pour enlever la principale, il faut d'abord en choisir une autre.
    assert_eq!(cameras.remove(first), None);
    assert!(cameras.set_main(second));
    assert_eq!(cameras.remove(first), Some(Camera::default()));
    assert_eq!(*cameras.main(), Camera::new(Vec3::Y));

    // Une caméra enlevée ne peut plus devenir la principale.
    assert!(!cameras.set_main(first));
    assert_eq!(cameras.main_id(), second);
}

#[test]
fn never_reuses_the_id_of_a_removed_camera() {
    let mut cameras = Cameras::default();
    let removed: CameraId = cameras.add(Camera::default());
    let controller = FreeCameraController::new(removed);
    cameras.remove(removed);
    let added = cameras.add(Camera::default());
    assert_ne!(added, removed);

    // Le contrôleur de la caméra enlevée ne se met pas à déplacer la nouvelle.
    let before = cameras.clone();
    controller.update(&mut cameras, &frame(&[KeyCode::KeyW]).input, SECOND);
    assert_eq!(cameras, before);
}
