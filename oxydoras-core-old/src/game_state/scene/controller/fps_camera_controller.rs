use std::time::Duration;
use crate::frame::views::input_view::InputView;
use crate::game_state::scene::camera::Camera;

pub struct FpsCameraController;

impl FpsCameraController {

    pub fn on_input(&mut self, input: &InputView, camera: &mut Camera, elapsed: &Duration) {

        let elapsed = elapsed.as_secs_f32();

        if input.is_key_down(glfw_sys::GLFW_KEY_UP) {
            camera.move_forward(elapsed);
        }

        if input.is_key_down(glfw_sys::GLFW_KEY_DOWN) {
            camera.move_backward(elapsed);
        }

        if input.is_key_down(glfw_sys::GLFW_KEY_LEFT) {
            camera.move_left(elapsed);
        }

        if input.is_key_down(glfw_sys::GLFW_KEY_RIGHT) {
            camera.move_right(elapsed);
        }

        if input.is_key_down(glfw_sys::GLFW_KEY_PAGE_UP) {
            camera.move_up(elapsed);
        }

        if input.is_key_down(glfw_sys::GLFW_KEY_PAGE_DOWN) {
            camera.move_down(elapsed);
        }

        if input.is_key_down(glfw_sys::GLFW_KEY_KP_4) {
            camera.rotate_kb(elapsed * -1.0, 0.0);
        }

        if input.is_key_down(glfw_sys::GLFW_KEY_KP_6) {
            camera.rotate_kb(elapsed, 0.0);
        }

        if input.is_key_down(glfw_sys::GLFW_KEY_KP_8) {
            camera.rotate_kb(0.0, elapsed * -1.0);
        }

        if input.is_key_down(glfw_sys::GLFW_KEY_KP_2) {
            camera.rotate_kb(0.0, elapsed);
        }

        if input.is_mouse_button_down(1) {
            let mouse_mvt = input.mouse_delta;
            camera.rotate(mouse_mvt.0 as _, mouse_mvt.1 as _);
        }

    }

}
