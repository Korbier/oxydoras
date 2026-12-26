use std::time::Duration;
use glam::Vec3;
use oxydoras_core::frame::views::input_view::InputView;
use oxydoras_core::game_state::scene::camera::Camera;

pub struct TopDownCameraController;

impl TopDownCameraController {

    pub fn on_input(&mut self, input: &InputView, camera: &mut Camera, elapsed: &Duration) {

        let elapsed = elapsed.as_secs_f32();

        if input.is_key_down(glfw_sys::GLFW_KEY_UP) {
            camera.move_up(elapsed);
        }

        if input.is_key_down(glfw_sys::GLFW_KEY_DOWN) {
            camera.move_down(elapsed);
        }

        if input.is_key_down(glfw_sys::GLFW_KEY_LEFT) {
            camera.move_left(elapsed);
        }

        if input.is_key_down(glfw_sys::GLFW_KEY_RIGHT) {
            camera.move_right(elapsed);
        }

        if input.is_key_released(glfw_sys::GLFW_KEY_KP_ADD) {
            camera.set(
                camera.center,
                Vec3::new(camera.eye.x, camera.eye.y + 1.0, camera.eye.z),
            );
        }

        if input.is_key_released(glfw_sys::GLFW_KEY_KP_SUBTRACT) && camera.eye.y > 1.0 {
            camera.set(
                camera.center,
                Vec3::new(camera.eye.x, camera.eye.y - 1.0, camera.eye.z),
            );
        }


    }


}

