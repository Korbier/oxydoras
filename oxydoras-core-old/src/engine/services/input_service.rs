use std::os::raw::c_int;
use std::sync::Arc;
use glfw_sys::{
    glfwSetCharCallback, glfwSetCursorEnterCallback, glfwSetCursorPosCallback,
    glfwSetFramebufferSizeCallback, glfwSetKeyCallback, glfwSetMouseButtonCallback,
    glfwSetScrollCallback, GLFWwindow,
};
use crate::engine::services::stat_service::stat_service::StatsService;
use crate::engine::services::window_service::WindowService;
use crate::frame::views::input_view::{InputView, KeySet};

pub struct InputDescription {

}

/// A keyboard event captured during the current frame.
#[derive(Clone, Debug)]
pub struct KeyEvent {
    /// GLFW key token (e.g. `glfw_sys::GLFW_KEY_A`).
    pub key: i32,
    /// `GLFW_PRESS`, `GLFW_RELEASE`, or `GLFW_REPEAT`.
    pub action: i32,
    /// Modifier bitmask (`GLFW_MOD_SHIFT`, `GLFW_MOD_CONTROL`, …).
    pub mods: i32,
}

pub struct InputService {

    _stats_service: Arc<StatsService>,
    screen_size: Option<(f32, f32)>,

    mouse_previous_x: f64,
    mouse_previous_y: f64,

    mouse_x: f64,
    mouse_y: f64,

    mouse_delta: (f64, f64),

    mouse_over: bool,

    /// State of up to 5 mouse buttons (indices 0–4 = GLFW_MOUSE_BUTTON_1–5).
    previous_mouse_buttons: [bool; 5],
    current_mouse_buttons: [bool; 5],

    /// Accumulated scroll offset since the last `clear_frame_events()` call.
    scroll_delta: (f64, f64),

    /// Keyboard events collected since the last `clear_frame_events()` call.
    key_events: Vec<KeyEvent>,

    /// Unicode characters typed since the last `clear_frame_events()` call.
    char_events: Vec<char>,

    previous_keys: KeySet,
    current_keys: KeySet,

}

impl InputService {
    pub(crate) fn snapshot(&self) -> InputView {
        InputView{
            mouse_x: self.mouse_x,
            mouse_y: self.mouse_y,
            mouse_delta: self.mouse_delta,
            mouse_over: self.mouse_over,
            previous_mouse_buttons: self.previous_mouse_buttons,
            current_mouse_buttons: self.current_mouse_buttons,
            scroll_delta: self.scroll_delta,
            // `KeySet` est `Copy` : cette copie est une simple copie de tableau (pas d'allocation,
            // pas de hashing), contrairement à l'ancien `HashSet<i32>::clone()`.
            previous_keys: self.previous_keys,
            current_keys: self.current_keys,
            key_events: self.key_events.clone(),
            char_events: self.char_events.clone(),
        }
    }
}

impl InputService {

    pub fn new(window: &WindowService, _description: &InputDescription, stats_service: Arc<StatsService>) -> Box<InputService> {

        let input = Box::new(InputService {
            _stats_service: stats_service,
            screen_size: None,
            mouse_previous_x: 0.0,
            mouse_previous_y: 0.0,
            mouse_x: 0.0,
            mouse_y: 0.0,
            mouse_delta: (0.0, 0.0),
            mouse_over: false,
            previous_mouse_buttons: [false; 5],
            current_mouse_buttons: [false; 5],
            scroll_delta: (0.0, 0.0),
            key_events: Vec::new(),
            char_events: Vec::new(),
            previous_keys: KeySet::new(),
            current_keys: KeySet::new(),
        });

        // SAFETY: window.glfw_window is a valid GLFW window created in Window::new;
        // storing `input` (heap-allocated Box) as the user pointer is safe because it
        // outlives all GLFW callbacks registered below.
        unsafe {
            glfw_sys::glfwSetWindowUserPointer(window.glfw_window, &*input as *const _ as *mut _);
        }

        unsafe {
            unsafe extern "C" fn cursor_enter_callback(window_ptr: *mut glfw_sys::GLFWwindow, entered: i32) {
                unsafe {
                    let input_ptr = glfw_sys::glfwGetWindowUserPointer(window_ptr) as *mut InputService;
                    if !input_ptr.is_null() {
                        (*input_ptr).mouse_over = entered == glfw_sys::GLFW_TRUE;
                    }
                }
            }
            glfwSetCursorEnterCallback(window.glfw_window, Some(cursor_enter_callback));
        }

        unsafe {
            unsafe extern "C" fn cursor_pos_callback(window_ptr: *mut glfw_sys::GLFWwindow, x: f64, y: f64) {
                unsafe {
                    let input_ptr = glfw_sys::glfwGetWindowUserPointer(window_ptr) as *mut InputService;
                    if !input_ptr.is_null() {
                        let input = &mut *input_ptr;
                        input.mouse_x = x;
                        input.mouse_y = y;
                    }
                }
            }
            glfwSetCursorPosCallback(window.glfw_window, Some(cursor_pos_callback));
        }

        unsafe {
            unsafe extern "C" fn scroll_callback(
                window_ptr: *mut GLFWwindow, xoffset: f64, yoffset: f64,
            ) {
                unsafe {
                    let input_ptr = glfw_sys::glfwGetWindowUserPointer(window_ptr) as *mut InputService;
                    if !input_ptr.is_null() {
                        let input = &mut *input_ptr;
                        input.scroll_delta.0 += xoffset;
                        input.scroll_delta.1 += yoffset;
                    }
                }
            }
            glfwSetScrollCallback(window.glfw_window, Some(scroll_callback));
        }

        unsafe {
            unsafe extern "C" fn mouse_button_callback(
                window_ptr: *mut GLFWwindow, button: c_int, action: c_int, _mods: c_int,
            ) {
                unsafe {

                    let input_ptr = glfw_sys::glfwGetWindowUserPointer(window_ptr) as *mut InputService;

                    if input_ptr.is_null() || button < 0 || button >= 5 {
                        return;
                    }

                    let input = &mut *input_ptr;

                    match action {
                        glfw_sys::GLFW_PRESS => {
                            input.current_mouse_buttons[button as usize] = true;
                        }
                        glfw_sys::GLFW_RELEASE => {
                            input.current_mouse_buttons[button as usize] = false;
                        }
                        glfw_sys::GLFW_REPEAT => {}
                        _ => {}
                    }

                }

            }
            glfwSetMouseButtonCallback(window.glfw_window, Some(mouse_button_callback));
        }

        unsafe {
            unsafe extern "C" fn key_callback(
                window_ptr: *mut GLFWwindow, key: c_int, _scancode: c_int, action: c_int, mods: c_int,
            ) {
                unsafe {

                    let input_ptr = glfw_sys::glfwGetWindowUserPointer(window_ptr) as *mut InputService;

                    if input_ptr.is_null() {
                        return;
                    }

                    let input = &mut *input_ptr;

                    match action {
                        glfw_sys::GLFW_PRESS => {
                            input.current_keys.insert(key);
                        }
                        glfw_sys::GLFW_RELEASE => {
                            input.current_keys.remove(key);
                        }
                        glfw_sys::GLFW_REPEAT => {}
                        _ => {}
                    }

                    input.key_events.push(KeyEvent { key, action, mods });

                }
            }
            glfwSetKeyCallback(window.glfw_window, Some(key_callback));
        }

        unsafe {
            unsafe extern "C" fn char_callback(window_ptr: *mut GLFWwindow, codepoint: u32) {
                unsafe {
                    let input_ptr = glfw_sys::glfwGetWindowUserPointer(window_ptr) as *mut InputService;
                    if !input_ptr.is_null() {
                        if let Some(c) = char::from_u32(codepoint) {
                            (*input_ptr).char_events.push(c);
                        }
                    }
                }
            }
            glfwSetCharCallback(window.glfw_window, Some(char_callback));
        }

        unsafe {
            unsafe extern "C" fn frame_buffer_resized_callback(
                window_ptr: *mut GLFWwindow, width: c_int, height: c_int,
            ) {
                unsafe {
                    let input_ptr = glfw_sys::glfwGetWindowUserPointer(window_ptr) as *mut InputService;
                    if !input_ptr.is_null() {
                        (*input_ptr).screen_size = Some((width as f32, height as f32));
                    }
                }
            }
            glfwSetFramebufferSizeCallback(window.glfw_window, Some(frame_buffer_resized_callback));
        }

        input
    }

    pub fn get_mouse_position(&self) -> (f64, f64) {
        (self.mouse_x, self.mouse_y)
    }

    pub fn get_mouse_movement(&self) -> (f64, f64) {
        self.mouse_delta
    }

    /// Accumulated scroll offset (x, y) since the last `clear_frame_events()`.
    pub fn get_scroll_delta(&self) -> (f64, f64) {
        self.scroll_delta
    }

    /// Keyboard events captured since the last `clear_frame_events()`.
    pub fn get_key_events(&self) -> &[KeyEvent] {
        &self.key_events
    }

    /// Unicode characters typed since the last `clear_frame_events()`.
    pub fn get_char_events(&self) -> &[char] {
        &self.char_events
    }

    pub fn begin_frame(&mut self) {

        self.scroll_delta = (0.0, 0.0);
        self.key_events.clear();
        self.char_events.clear();

        self.previous_keys = self.current_keys;
        self.previous_mouse_buttons = self.current_mouse_buttons;

        self.mouse_delta = if self.mouse_over {
            (self.mouse_x - self.mouse_previous_x, self.mouse_y - self.mouse_previous_y)
        } else {
            (0.0, 0.0)
        };

        self.mouse_previous_x = self.mouse_x;
        self.mouse_previous_y = self.mouse_y;

    }

    pub fn take_screen_size(&mut self) -> Option<(f32, f32)> {
        self.screen_size.take()
    }

}