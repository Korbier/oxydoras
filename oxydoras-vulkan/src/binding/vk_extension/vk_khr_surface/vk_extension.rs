use crate::binding::two_step_call;
use crate::binding::vk_allocator::AllocationCallbacks;
use crate::binding::vk_extension::vk_khr_surface::vk_surface_capabilities_khr::VkSurfaceCapabilitiesKHR;
use crate::binding::vk_extension::vk_khr_surface::vk_surface_format_khr::VkSurfaceFormatKHR;
use crate::binding::vk_extension::vk_khr_surface::vk_types::VkPresentModeKHR;
use crate::binding::vk_extension::vk_khr_surface::vk_win32_surface_create_info_khr::VkWin32SurfaceCreateInfoKHR;
use crate::binding::vk_load_error::VkLoadError;
use crate::binding::vk_vulkan_1_0;
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_types::VkBool32;
use std::ffi::c_void;
use std::ptr;

/// Les fonctions de `VK_KHR_surface`, communes à tous les systèmes.
#[derive(Debug)]
pub struct VkExtension {
    vk_destroy_surface_khr: VkDestroySurfaceKHR,
    vk_get_physical_device_surface_support_khr: VkGetPhysicalDeviceSurfaceSupportKHR,
    vk_get_physical_device_surface_capabilities_khr: VkGetPhysicalDeviceSurfaceCapabilitiesKHR,
    vk_get_physical_device_surface_formats_khr: VkGetPhysicalDeviceSurfaceFormatsKHR,
    vk_get_physical_device_surface_present_modes_khr: VkGetPhysicalDeviceSurfacePresentModesKHR,
}

impl VkExtension {
    pub(crate) fn new(vulkan: &vk_vulkan_1_0::vk_vulkan::VkVulkan, instance: &VkHandle) -> Result<Self, VkLoadError> {
        // SAFETY: chaque type est la signature de la fonction demandée.
        unsafe {
            Ok(Self {
                vk_destroy_surface_khr: vulkan.vk_get_instance_proc(instance, c"vkDestroySurfaceKHR")?,
                vk_get_physical_device_surface_support_khr: vulkan.vk_get_instance_proc(instance, c"vkGetPhysicalDeviceSurfaceSupportKHR")?,
                vk_get_physical_device_surface_capabilities_khr: vulkan.vk_get_instance_proc(instance, c"vkGetPhysicalDeviceSurfaceCapabilitiesKHR")?,
                vk_get_physical_device_surface_formats_khr: vulkan.vk_get_instance_proc(instance, c"vkGetPhysicalDeviceSurfaceFormatsKHR")?,
                vk_get_physical_device_surface_present_modes_khr: vulkan.vk_get_instance_proc(instance, c"vkGetPhysicalDeviceSurfacePresentModesKHR")?,
            })
        }
    }
}

type VkDestroySurfaceKHR = unsafe extern "system" fn(
    instance: VkHandle,
    surface: VkNonDispatchableHandle,
    p_allocator: *const AllocationCallbacks,
);

type VkGetPhysicalDeviceSurfaceSupportKHR = unsafe extern "system" fn(
    physical_device: VkHandle,
    queue_family_index: u32,
    surface: VkNonDispatchableHandle,
    p_supported: *mut VkBool32,
) -> VkResult;

type VkGetPhysicalDeviceSurfaceCapabilitiesKHR = unsafe extern "system" fn(
    physical_device: VkHandle,
    surface: VkNonDispatchableHandle,
    p_surface_capabilities: *mut VkSurfaceCapabilitiesKHR,
) -> VkResult;

type VkGetPhysicalDeviceSurfaceFormatsKHR = unsafe extern "system" fn(
    physical_device: VkHandle,
    surface: VkNonDispatchableHandle,
    p_surface_format_count: *mut u32,
    p_surface_formats: *mut VkSurfaceFormatKHR,
) -> VkResult;

type VkGetPhysicalDeviceSurfacePresentModesKHR = unsafe extern "system" fn(
    physical_device: VkHandle,
    surface: VkNonDispatchableHandle,
    p_present_mode_count: *mut u32,
    p_present_modes: *mut VkPresentModeKHR,
) -> VkResult;

impl VkExtension {

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkDestroySurfaceKHR.html>"]
    pub fn vk_destroy_surface_khr(&self, instance: &VkHandle, surface: VkNonDispatchableHandle) {
        unsafe { (self.vk_destroy_surface_khr)(*instance, surface, ptr::null()) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkGetPhysicalDeviceSurfaceSupportKHR.html>"]
    pub fn vk_get_physical_device_surface_support_khr(
        &self,
        physical_device: &VkHandle,
        queue_family_index: u32,
        surface: VkNonDispatchableHandle,
        supported: &mut VkBool32,
    ) -> VkResult {
        unsafe {
            (self.vk_get_physical_device_surface_support_khr)(*physical_device, queue_family_index, surface, supported)
        }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkGetPhysicalDeviceSurfaceCapabilitiesKHR.html>"]
    pub fn vk_get_physical_device_surface_capabilities_khr(
        &self,
        physical_device: &VkHandle,
        surface: VkNonDispatchableHandle,
        surface_capabilities: &mut VkSurfaceCapabilitiesKHR,
    ) -> VkResult {
        unsafe {
            (self.vk_get_physical_device_surface_capabilities_khr)(*physical_device, surface, surface_capabilities)
        }
    }

    /// Ajoute à `surface_formats` les formats acceptés par la surface.
    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkGetPhysicalDeviceSurfaceFormatsKHR.html>"]
    pub fn vk_get_physical_device_surface_formats_khr(
        &self,
        physical_device: &VkHandle,
        surface: VkNonDispatchableHandle,
        surface_formats: &mut Vec<VkSurfaceFormatKHR>,
    ) -> VkResult {
        let result = two_step_call(|count, data| unsafe {
            (self.vk_get_physical_device_surface_formats_khr)(*physical_device, surface, count, data)
        });

        match result {
            Ok(formats) => {
                surface_formats.extend(formats);
                VkResult::VK_SUCCESS
            }
            Err(error) => error,
        }
    }

    /// Ajoute à `present_modes` les modes de présentation acceptés par la surface.
    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkGetPhysicalDeviceSurfacePresentModesKHR.html>"]
    pub fn vk_get_physical_device_surface_present_modes_khr(
        &self,
        physical_device: &VkHandle,
        surface: VkNonDispatchableHandle,
        present_modes: &mut Vec<VkPresentModeKHR>,
    ) -> VkResult {
        let result = two_step_call(|count, data| unsafe {
            (self.vk_get_physical_device_surface_present_modes_khr)(*physical_device, surface, count, data)
        });

        match result {
            Ok(modes) => {
                present_modes.extend(modes);
                VkResult::VK_SUCCESS
            }
            Err(error) => error,
        }
    }

}

/// La fonction de `VK_KHR_win32_surface`, qui crée une surface pour une fenêtre Windows.
#[derive(Debug)]
pub struct VkWin32Extension {
    vk_create_win32_surface_khr: VkCreateWin32SurfaceKHR,
}

impl VkWin32Extension {
    pub(crate) fn new(vulkan: &vk_vulkan_1_0::vk_vulkan::VkVulkan, instance: &VkHandle) -> Result<Self, VkLoadError> {
        Ok(Self {
            // SAFETY: le type est la signature de la fonction demandée.
            vk_create_win32_surface_khr: unsafe { vulkan.vk_get_instance_proc(instance, c"vkCreateWin32SurfaceKHR")? },
        })
    }
}

type VkCreateWin32SurfaceKHR = unsafe extern "system" fn(
    instance: VkHandle,
    p_create_info: *const VkWin32SurfaceCreateInfoKHR,
    p_allocator: *const AllocationCallbacks,
    p_surface: *mut VkNonDispatchableHandle,
) -> VkResult;

impl VkWin32Extension {

    /// `hinstance` est celui du programme (`GetModuleHandleW(null)`), `hwnd` la fenêtre.
    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCreateWin32SurfaceKHR.html>"]
    pub fn vk_create_win32_surface_khr(
        &self,
        instance: &VkHandle,
        hinstance: *mut c_void,
        hwnd: *mut c_void,
        surface: &mut VkNonDispatchableHandle,
    ) -> VkResult {
        let create_info = VkWin32SurfaceCreateInfoKHR::from(hinstance, hwnd);
        unsafe { (self.vk_create_win32_surface_khr)(*instance, &create_info, ptr::null(), surface) }
    }

}
