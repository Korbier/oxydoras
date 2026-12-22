use crate::binding::vk_extension::vk_khr_surface::vk_flags::VkWin32SurfaceCreateFlagsKHR;
use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use std::ffi::c_void;
use std::ptr;

#[repr(C)]
#[derive(Debug)]
pub struct VkWin32SurfaceCreateInfoKHR {
    pub s_type: VkInfoStructureType,
    pub p_next: *const c_void,
    pub flags: VkWin32SurfaceCreateFlagsKHR,
    pub hinstance: *mut c_void,
    pub hwnd: *mut c_void,
}

impl VkWin32SurfaceCreateInfoKHR {
    pub fn from(hinstance: *mut c_void, hwnd: *mut c_void) -> Self {
        Self {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_WIN32_SURFACE_CREATE_INFO_KHR,
            p_next: ptr::null(),
            flags: VkWin32SurfaceCreateFlagsKHR::default(),
            hinstance,
            hwnd,
        }
    }
}
