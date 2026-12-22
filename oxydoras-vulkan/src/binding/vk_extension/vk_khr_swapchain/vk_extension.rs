use crate::binding::vk_allocator::AllocationCallbacks;
use crate::binding::vk_extension::vk_khr_swapchain::vk_swapchain_create_info_khr::VkSwapchainCreateInfoKHR;
use crate::binding::vk_vulkan::VkVulkan;
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use std::ptr;
use crate::binding::two_step_call;
use crate::binding::vk_extension::vk_khr_swapchain::vk_present_info_khr::VkPresentInfoKHR;

pub fn vk_create_swap_chain_khr(vk_vulkan: &VkVulkan, instance_handle: &VkHandle, device_handle: &VkHandle, swap_chain_creation_info: VkSwapchainCreateInfoKHR, p_swap_chain: &mut VkNonDispatchableHandle,) -> VkResult {

    type VkCreateSwapchainKHR = unsafe extern "system" fn(
        device: *const u8,
        p_create_info: *const VkSwapchainCreateInfoKHR,
        p_allocator: *const AllocationCallbacks,
        p_surface: *mut VkNonDispatchableHandle,
    ) -> VkResult;

    let vk_create_swap_chain_khr: VkCreateSwapchainKHR = vk_vulkan
        .vk_vulkan_1_0
        .vk_get_instance_proc(instance_handle, b"vkCreateSwapchainKHR\0");

    unsafe {
        vk_create_swap_chain_khr(
            device_handle.raw_ptr(),
            &swap_chain_creation_info,
            ptr::null(),
            p_swap_chain,
        )
    }

}

pub fn vk_destroy_swap_chain_khr(
    vk_vulkan: &VkVulkan,
    instance_handle: VkHandle,
    device_handle: VkHandle,
    swap_chain_handle: VkNonDispatchableHandle,
) {

    type VkDestroySwapchainKHR = unsafe extern "system" fn(
        instance: VkHandle,
        swap_chain: VkNonDispatchableHandle,
        p_allocator: *const AllocationCallbacks,
    );

    let vk_destroy_swap_chain_khr: VkDestroySwapchainKHR = vk_vulkan.vk_vulkan_1_0.vk_get_instance_proc(&instance_handle, b"vkDestroySwapchainKHR\0");

    unsafe {
        vk_destroy_swap_chain_khr( device_handle, swap_chain_handle, ptr::null(), );
    }

}

pub fn vk_get_swapchain_images_khr(
    vk_vulkan: &VkVulkan,
    instance_handle: VkHandle,
    device_handle: VkHandle,
    swap_chain_handle: VkNonDispatchableHandle,
    swap_chain_images: &mut Vec<VkNonDispatchableHandle>,
) -> VkResult {

    type VkGetSwapchainImagesKHR = unsafe extern "system" fn(
        device: VkHandle,
        swap_chain: VkNonDispatchableHandle,
        p_swap_chain_image_count: *mut u32,
        p_swap_chain_images: *mut VkNonDispatchableHandle,
    ) -> VkResult;

    let vk_get_swapchain_images_khr: VkGetSwapchainImagesKHR = vk_vulkan.vk_vulkan_1_0.vk_get_instance_proc(&instance_handle, b"vkGetSwapchainImagesKHR\0");

    let result = two_step_call(|count, data| unsafe {
        vk_get_swapchain_images_khr(device_handle, swap_chain_handle, count, data, )
    });

    if let Ok(devices) = &result {
        devices
            .iter()
            .for_each(|handle| swap_chain_images.push(*handle));
        return VkResult::VK_SUCCESS;
    }

    result.err().unwrap()

}

pub fn vk_acquire_next_image_khr(
    vk_vulkan: &VkVulkan,
    instance_handle: VkHandle, device_handle: VkHandle,
    swap_chain_handle: VkNonDispatchableHandle,
    timeout: u64,
    semaphore_handle: VkNonDispatchableHandle, fence_handle: VkNonDispatchableHandle, p_image_index: &mut u32,
) -> VkResult {

    type VkAcquireNextImageKHR = unsafe extern "system" fn(
        device: VkHandle, swap_chain: VkNonDispatchableHandle,
        timeout: u64, semaphore: VkNonDispatchableHandle,
        fence: VkNonDispatchableHandle, p_image_index: *mut u32,
    ) -> VkResult;

    let vk_acquire_next_image_khr: VkAcquireNextImageKHR = vk_vulkan.vk_vulkan_1_0.vk_get_instance_proc(&instance_handle, b"vkAcquireNextImageKHR\0");

    unsafe {
        vk_acquire_next_image_khr(device_handle, swap_chain_handle, timeout, semaphore_handle, fence_handle, p_image_index, )
    }

}

pub fn vk_queue_present_khr(vk_vulkan: &VkVulkan, instance_handle: VkHandle, queue_handle: VkHandle, p_present_info: &mut VkPresentInfoKHR,) -> VkResult {

    type VkQueuePresentKHR = unsafe extern "system" fn(queue: VkHandle, p_present_info: *mut VkPresentInfoKHR,) -> VkResult;
    let vk_queue_present_khr: VkQueuePresentKHR = vk_vulkan.vk_vulkan_1_0.vk_get_instance_proc(&instance_handle, b"vkQueuePresentKHR\0");

    unsafe {
        vk_queue_present_khr(queue_handle, p_present_info, )
    }

}
