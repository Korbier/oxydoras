use std::ffi::{c_int, CStr};
use std::sync::Arc;
use glfw_sys::{glfwCreateWindow, glfwCreateWindowSurface, glfwGetError, glfwInit, glfwMakeContextCurrent, glfwPollEvents, glfwTerminate, glfwWindowHint, glfwWindowShouldClose, GLFWwindow, VkInstance, VkResult_VK_SUCCESS, VkSurfaceKHR, GLFW_CLIENT_API, GLFW_FALSE, GLFW_MAXIMIZED, GLFW_NO_API, GLFW_RESIZABLE, GLFW_TRUE};
use oxydoras_vulkan::wrappers::surface::Surface;
use crate::common::error::CoreError;
use crate::engine::services::stat_service::stat_service::StatsService;

pub struct WindowDescription {
    pub window_resizable: bool,
    pub window_maximized: bool,
    pub window_width: u32,
    pub window_height: u32,
    pub window_title: String,
}

pub struct WindowService {
    pub glfw_window: *mut GLFWwindow,
    _stats_service: Arc<StatsService>,
}

impl WindowService {

    pub fn new(description: &WindowDescription, stats_service: Arc<StatsService>) -> Result<Self, CoreError> {
        // SAFETY: all GLFW calls are guarded by the init check inside new_unsafe.
        unsafe {
            WindowService::new_unsafe(description, stats_service)
        }
    }

    pub fn should_close(&self) -> bool {
        // SAFETY: self.glfw_window is a valid initialized GLFW window created in new().
        unsafe {
            glfwWindowShouldClose(self.glfw_window) != 0
        }
    }

    pub fn framebuffer_size(&self) -> (f32, f32) {
        let mut width = 0;
        let mut height = 0;
        unsafe {
            glfw_sys::glfwGetFramebufferSize(self.glfw_window, &mut width, &mut height);
        }
        (width as f32, height as f32)
    }

    pub fn poll_events(&self) {
        // SAFETY: GLFW is initialized (guaranteed by Window::new).
        unsafe {
            glfwPollEvents();
        }
    }

    pub fn destroy(&mut self) {
        // SAFETY: terminates GLFW; Window::destroy is called once at shutdown.
        unsafe {
            glfwTerminate();
        }
    }

    pub fn set_title(&self, title: String) {
        // SAFETY: self.glfw_window is valid; title bytes end with a null terminator
        // because Configuration::title is expected to be null-terminated.
        unsafe {
            glfw_sys::glfwSetWindowTitle(self.glfw_window, title.as_bytes().as_ptr() as *const i8);
        }
    }

    pub fn create_vk_surface(&self, instance: &oxydoras_vulkan::wrappers::instance::Instance) -> Result<Surface, CoreError> {

       unsafe {

            let mut vk_surface_handle = VkSurfaceKHR::default();

            let result = glfwCreateWindowSurface(instance.handle().0 as VkInstance, self.glfw_window, std::ptr::null(), &mut vk_surface_handle, );

            if result != VkResult_VK_SUCCESS {
                Err(CoreError::WindowGlfwCreateWindowSurface(result))
            } else {
                Surface::from_handle(vk_surface_handle as *mut u64).or_else(|err| Err(CoreError::VulkanError(err)))
            }

        }
    }
}

//Private
impl WindowService {

    unsafe fn new_unsafe(window_description: &WindowDescription, stats_service: Arc<StatsService>) -> Result<Self, CoreError> {

        unsafe {

            let mut description: *const i8 = std::ptr::null();

            if glfwInit() != GLFW_TRUE {
                glfwGetError(&mut description);
                let msg = if description.is_null() {
                    String::from("unknown error")
                } else {
                    // SAFETY: glfwGetError sets description to a valid C string on failure.
                    CStr::from_ptr(description).to_string_lossy().into_owned()
                };
                return Err(CoreError::WindowGlfwInit(msg));
            }

            glfwWindowHint(GLFW_CLIENT_API, GLFW_NO_API);

            WindowService::apply_hint(GLFW_RESIZABLE, window_description.window_resizable);
            WindowService::apply_hint(GLFW_MAXIMIZED, window_description.window_maximized);

            let win = glfwCreateWindow(
                window_description.window_width as c_int,
                window_description.window_height as c_int,
                window_description.window_title.as_bytes().as_ptr() as *const i8,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            );

            if win.is_null() {
                glfwGetError(&mut description);
                let msg = if description.is_null() {
                    String::from("unknown error")
                } else {
                    // SAFETY: glfwGetError sets description to a valid C string on failure.
                    CStr::from_ptr(description).to_string_lossy().into_owned()
                };
                glfwTerminate();
                return Err(CoreError::WindowGlfwWindow(msg));
            }

            glfwMakeContextCurrent(win);

            Ok(WindowService {
                glfw_window: win,
                _stats_service: stats_service
            })

        }

    }

    fn apply_hint(hint: i32, value: bool ) {
        // SAFETY: called after glfwInit succeeds; hint and value are valid GLFW constants.
        unsafe {
            if value {
                glfwWindowHint(hint, GLFW_TRUE);
            } else {
                glfwWindowHint(hint, GLFW_FALSE);
            }
        }
    }

}
