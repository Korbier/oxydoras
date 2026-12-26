//! Exemple : placer une caméra, la déplacer au clavier et à la souris, et savoir où un point du monde arrive à l'écran.

use std::f32::consts::FRAC_PI_2;
use std::time::Duration;

use oxydoras_core::glam::{Vec2, Vec3};
use oxydoras_core::input::{ElementState, Input, InputView, KeyCode, MouseButton};
use oxydoras_core::scene::{Camera, Cameras, FreeCameraController, Projection};

const ASPECT_RATIO: f32 = 2.0;
const SECOND: Duration = Duration::from_secs(1);

#[track_caller]
fn assert_near(actual: Vec3, expected: Vec3) {
    assert!(actual.abs_diff_eq(expected, 1e-4), "{actual} au lieu de {expected}");
}

/// La place d'un point à l'écran, de -1 à 1 : x vers la droite, y vers le bas, puis la profondeur, de 1 (tout près) à 0 (au loin).
fn project(camera: &Camera, point: Vec3) -> Vec3 {
    camera.clip_from_world(ASPECT_RATIO).project_point3(point)
}

#[test]
fn projects_the_world_onto_the_screen() {
    // Un angle de 90° : à 10 m, l'image montre 10 m vers le haut, et 20 m vers la droite puisqu'elle est deux fois plus large.
    let mut camera = Camera::new(Vec3::new(0.0, 0.0, 10.0));
    camera.projection = Projection { vertical_fov: FRAC_PI_2, near: 1.0, far: 100.0 };

    assert_near(project(&camera, Vec3::ZERO).truncate().extend(0.0), Vec3::ZERO);
    assert_near(project(&camera, Vec3::new(20.0, 0.0, 0.0)).truncate().extend(0.0), Vec3::X);
    // Y monte dans le monde, et descend dans Vulkan : le haut de l'image est à -1.
    assert_near(project(&camera, Vec3::new(0.0, 10.0, 0.0)).truncate().extend(0.0), Vec3::NEG_Y);

    // La profondeur est inversée : 1 au plus près, 0 au plus loin.
    assert_near(project(&camera, Vec3::new(0.0, 0.0, 9.0)), Vec3::Z);
    assert_near(project(&camera, Vec3::new(0.0, 0.0, -90.0)), Vec3::ZERO);
}

#[test]
fn tells_apart_two_distant_surfaces() {
    let camera = Camera::default();
    for distance in [10.0, 100.0, 500.0, 900.0] {
        let depth = |distance: f32| project(&camera, Vec3::NEG_Z * distance).z;
        assert!(depth(distance) > depth(distance + 0.001), "à {distance} m, un millimètre suffit");
    }
}

#[test]
fn looks_at_a_point() {
    for position in [Vec3::new(3.0, 4.0, 5.0), Vec3::new(-3.0, -1.0, 5.0), Vec3::new(0.0, 2.0, -5.0), Vec3::new(4.0, 0.0, 0.0), Vec3::new(0.0, 8.0, 0.0), Vec3::new(0.0, -8.0, 0.0)] {
        let mut camera = Camera::new(position);
        camera.look_at(Vec3::ZERO);
        assert_near(camera.forward(), -position.normalize());
        assert!(project(&camera, Vec3::ZERO).truncate().abs_diff_eq(Vec2::ZERO, 1e-4), "le point visé est au centre, depuis {position}");
        assert!(camera.right().y.abs() < 1e-6, "l'horizon reste droit, depuis {position}");
    }

    // Se viser soi-même n'a pas de sens : la caméra ne bouge pas.
    let mut camera = Camera { yaw: 1.0, pitch: 0.5, ..Camera::new(Vec3::ONE) };
    let before = camera;
    camera.look_at(Vec3::ONE);
    assert_eq!(camera, before);
}

#[test]
fn never_turns_upside_down() {
    let mut camera = Camera::default();
    camera.rotate(0.0, 10.0);
    assert_near(camera.forward(), Vec3::Y);
    camera.rotate(0.0, -20.0);
    assert_near(camera.forward(), Vec3::NEG_Y);
    assert!(camera.clip_from_world(ASPECT_RATIO).is_finite());
}

/// Une frame pendant laquelle ces touches sont tenues.
fn hold(keys: &[KeyCode]) -> InputView {
    let mut input = Input::default();
    for key in keys {
        input.key_event(*key, ElementState::Pressed);
    }
    input.take_view()
}

#[test]
fn moves_with_the_keyboard() {
    let moved = |keys: &[KeyCode], elapsed: Duration| {
        let mut cameras = Cameras::default();
        let controller = FreeCameraController { speed: 2.0, ..FreeCameraController::new(cameras.main_id()) };
        controller.update(&mut cameras, &hold(keys), elapsed);
        cameras.main().position
    };

    // Sans rotation, devant est vers -Z.
    assert_near(moved(&[KeyCode::KeyW], SECOND), Vec3::new(0.0, 0.0, -2.0));
    assert_near(moved(&[KeyCode::ArrowDown], SECOND), Vec3::new(0.0, 0.0, 2.0));
    assert_near(moved(&[KeyCode::KeyD], SECOND), Vec3::new(2.0, 0.0, 0.0));
    assert_near(moved(&[KeyCode::ArrowLeft], SECOND), Vec3::new(-2.0, 0.0, 0.0));
    assert_near(moved(&[KeyCode::PageUp], SECOND), Vec3::new(0.0, 2.0, 0.0));
    assert_near(moved(&[KeyCode::KeyW], SECOND / 4), Vec3::new(0.0, 0.0, -0.5));

    // Ni deux touches pour la même direction, ni une diagonale ne vont plus vite. Deux touches opposées s'annulent.
    assert_near(moved(&[KeyCode::KeyW, KeyCode::ArrowUp], SECOND), Vec3::new(0.0, 0.0, -2.0));
    assert!((moved(&[KeyCode::KeyW, KeyCode::KeyD], SECOND).length() - 2.0).abs() < 1e-4);
    assert_near(moved(&[KeyCode::KeyW, KeyCode::KeyS], SECOND), Vec3::ZERO);
}

#[test]
fn turns_with_the_mouse() {
    let turned = |invert_y: bool, button: MouseButton, x: f64, y: f64| {
        let mut input = Input::default();
        input.mouse_button_event(button, ElementState::Pressed);
        input.mouse_moved(x, y);
        let mut cameras = Cameras::default();
        let controller = FreeCameraController { sensitivity: 0.01, invert_y, ..FreeCameraController::new(cameras.main_id()) };
        controller.update(&mut cameras, &input.take_view(), SECOND);
        cameras.main().forward()
    };
    let quarter_turn = 100.0 * std::f64::consts::FRAC_PI_2;

    assert_near(turned(false, MouseButton::Right, quarter_turn, 0.0), Vec3::X);
    // Vers le bas de l'écran, y est positif.
    assert_near(turned(false, MouseButton::Right, 0.0, quarter_turn), Vec3::NEG_Y);
    assert_near(turned(true, MouseButton::Right, 0.0, quarter_turn), Vec3::Y);

    // Sans le bouton droit, la souris sert à autre chose.
    assert_near(turned(false, MouseButton::Left, quarter_turn, quarter_turn), Vec3::NEG_Z);
}
