use crate::binding::vk_allocator::AllocationCallbacks;
use crate::binding::vk_extension::vk_khr_surface::vk_surface_capabilities_khr::VkSurfaceCapabilitiesKHR;
use crate::binding::vk_extension::vk_khr_surface::vk_surface_format_khr::VkSurfaceFormatKHR;
use crate::binding::vk_extension::vk_khr_surface::vk_types::VkPresentModeKHR;
use crate::binding::vk_extension::vk_khr_surface::vk_win32_surface_create_info_khr::VkWin32SurfaceCreateInfoKHR;
use crate::binding::vk_vulkan::VkVulkan;
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use std::ptr;
use crate::binding::two_step_call;

pub fn vk_create_surface_khr(
    vk_vulkan: &VkVulkan,
    instance_handle: VkHandle,
    window_handle: *mut std::ffi::c_void,
    p_surface: &mut VkNonDispatchableHandle,
) -> VkResult {

    type VkCreateWin32SurfaceKHR = unsafe extern "system" fn(
        instance: VkHandle,
        p_create_info: *const VkWin32SurfaceCreateInfoKHR,
        p_allocator: *const AllocationCallbacks,
        p_surface: *mut VkNonDispatchableHandle,
    ) -> VkResult;

    let win32_surface_create_info = VkWin32SurfaceCreateInfoKHR::from(window_handle, window_handle);

    let vk_create_surface_khr: VkCreateWin32SurfaceKHR = vk_vulkan.vk_vulkan_1_0.vk_get_instance_proc(&instance_handle, b"vkCreateWin32SurfaceKHR\0");
    unsafe {
        vk_create_surface_khr(instance_handle, &win32_surface_create_info, ptr::null(), p_surface,)
    }

}

pub fn vk_destroy_surface_khr(
    vk_vulkan: &VkVulkan,
    instance_handle: VkHandle,
    surface_handle: VkNonDispatchableHandle,
) {
    type VkDestroySurfaceKHR = unsafe extern "system" fn(
        instance: VkHandle,
        surface: VkNonDispatchableHandle,
        p_allocator: *const AllocationCallbacks,
    );

    unsafe {
        let vk_destroy_surface_khr: VkDestroySurfaceKHR = vk_vulkan.vk_vulkan_1_0.vk_get_instance_proc(&instance_handle, b"vkDestroySurfaceKHR\0");
        vk_destroy_surface_khr(
            instance_handle,
            surface_handle,
            ptr::null(),
        );
    }
}

pub unsafe fn vk_get_physical_device_surface_support_khr(
    vk_vulkan: &VkVulkan,
    instance_handle: VkHandle,
    physical_device: VkHandle,
    queue_family_index: u32,
    surface: VkNonDispatchableHandle,
    supported: *mut u32,
) -> VkResult { unsafe {
    type VkGetPhysicalDeviceSurfaceSupportKHR = unsafe extern "system" fn(
        physical_device: VkHandle,
        queue_family_index: u32,
        surface: VkNonDispatchableHandle,
        p_supported: *mut u32,
    ) -> VkResult;
    let vk_get_physical_device_surface_support_khr: VkGetPhysicalDeviceSurfaceSupportKHR = vk_vulkan.vk_vulkan_1_0.vk_get_instance_proc(&instance_handle, b"vkGetPhysicalDeviceSurfaceSupportKHR\0");
    vk_get_physical_device_surface_support_khr(physical_device, queue_family_index, surface, supported, )
}}

pub fn vk_get_physical_device_surface_capabilities_khr(
    vk_vulkan: &VkVulkan,
    instance_handle: &VkHandle,
    physical_device: VkHandle,
    surface: VkNonDispatchableHandle,
    surface_capabilities: &mut VkSurfaceCapabilitiesKHR,
) -> VkResult {
    type VkGetPhysicalDeviceSurfaceCapabilitiesKHR = unsafe extern "system" fn(
        physical_device: VkHandle,
        surface: VkNonDispatchableHandle,
        p_surface_capabilities: *mut VkSurfaceCapabilitiesKHR,
    ) -> VkResult;
    unsafe {
        let vk_get_physical_device_surface_capabilities_khr: VkGetPhysicalDeviceSurfaceCapabilitiesKHR = vk_vulkan.vk_vulkan_1_0.vk_get_instance_proc(instance_handle, b"vkGetPhysicalDeviceSurfaceCapabilitiesKHR\0");
        vk_get_physical_device_surface_capabilities_khr(physical_device, surface, surface_capabilities,)
    }
}

pub fn vk_get_physical_device_surface_formats_khr(
    vk_vulkan: &VkVulkan,
    instance_handle: VkHandle,
    physical_device: VkHandle,
    surface: VkNonDispatchableHandle,
    surface_formats: &mut Vec<VkSurfaceFormatKHR>,
) -> VkResult {
    type VkGetPhysicalDeviceSurfaceFormatsKHR = unsafe extern "system" fn(
        physical_device: VkHandle,
        surface: VkNonDispatchableHandle,
        p_surface_format_count: *mut u32,
        p_surface_formats: *mut VkSurfaceFormatKHR,
    ) -> VkResult;

    let result = two_step_call(|count, data| unsafe {
        let vk_get_physical_device_surface_formats_khr: VkGetPhysicalDeviceSurfaceFormatsKHR =
            vk_vulkan
                .vk_vulkan_1_0
                .vk_get_instance_proc(&instance_handle, b"vkGetPhysicalDeviceSurfaceFormatsKHR\0");
        vk_get_physical_device_surface_formats_khr(physical_device, surface, count, data,)
    });

    if let Ok(devices) = &result {
        devices
            .iter()
            .for_each(|surface_format| surface_formats.push(*surface_format));
        return VkResult::VK_SUCCESS;
    }

    result.err().unwrap()
}

pub fn vk_get_physical_device_surface_present_modes_khr(
    vk_vulkan: &VkVulkan,
    instance_handle: VkHandle,
    physical_device: VkHandle,
    surface: VkNonDispatchableHandle,
    present_modes: &mut Vec<VkPresentModeKHR>,
) -> VkResult {
    type VkGetPhysicalDeviceSurfacePresentModesKHR = unsafe extern "system" fn(
        physical_device: VkHandle,
        surface: VkNonDispatchableHandle,
        p_present_mode_count: *mut u32,
        p_present_modes: *mut VkPresentModeKHR,
    ) -> VkResult;

    let result = two_step_call(|count, data| unsafe {
        let vk_get_physical_device_surface_present_modes_khr: VkGetPhysicalDeviceSurfacePresentModesKHR = vk_vulkan.vk_vulkan_1_0.vk_get_instance_proc(&instance_handle, b"vkGetPhysicalDeviceSurfacePresentModesKHR\0");
        vk_get_physical_device_surface_present_modes_khr(physical_device, surface, count, data,)
    });

    if let Ok(devices) = &result {
        devices
            .iter()
            .for_each(|present_mode| present_modes.push(*present_mode));
        return VkResult::VK_SUCCESS;
    }

    result.err().unwrap()
}
