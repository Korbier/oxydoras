use crate::binding::two_step_call;
use crate::binding::vk_allocator::AllocationCallbacks;
use crate::binding::vk_device_fn::VkDeviceFn;
use crate::binding::vk_extension::vk_khr_swapchain::vk_present_info_khr::VkPresentInfoKHR;
use crate::binding::vk_extension::vk_khr_swapchain::vk_swapchain_create_info_khr::VkSwapchainCreateInfoKHR;
use crate::binding::vk_load_error::VkLoadError;
use crate::binding::vk_loader::VkLoader;
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use std::ptr;

/// Les fonctions de `VK_KHR_swapchain`, prises directement dans le pilote du device.
#[derive(Debug)]
pub struct VkExtension {
    vk_create_swapchain_khr: VkDeviceFn<VkCreateSwapchainKHR>,
    vk_destroy_swapchain_khr: VkDeviceFn<VkDestroySwapchainKHR>,
    vk_get_swapchain_images_khr: VkDeviceFn<VkGetSwapchainImagesKHR>,
    vk_acquire_next_image_khr: VkDeviceFn<VkAcquireNextImageKHR>,
    vk_queue_present_khr: VkDeviceFn<VkQueuePresentKHR>,
}

impl VkExtension {
    /// `loader` doit viser un device : la bibliothèque exporte ces fonctions même quand l'extension n'est pas
    /// activée, seul le device sait répondre.
    pub(crate) fn new(loader: &VkLoader) -> Result<Self, VkLoadError> {
        // SAFETY: chaque type est la signature de la fonction demandée.
        unsafe {
            Ok(Self {
                vk_create_swapchain_khr: loader.get_device(c"vkCreateSwapchainKHR")?,
                vk_destroy_swapchain_khr: loader.get_device(c"vkDestroySwapchainKHR")?,
                vk_get_swapchain_images_khr: loader.get_device(c"vkGetSwapchainImagesKHR")?,
                vk_acquire_next_image_khr: loader.get_device(c"vkAcquireNextImageKHR")?,
                vk_queue_present_khr: loader.get_device(c"vkQueuePresentKHR")?,
            })
        }
    }
}

type VkCreateSwapchainKHR = unsafe extern "system" fn(
    device: VkHandle,
    p_create_info: *const VkSwapchainCreateInfoKHR,
    p_allocator: *const AllocationCallbacks,
    p_swapchain: *mut VkNonDispatchableHandle,
) -> VkResult;

type VkDestroySwapchainKHR = unsafe extern "system" fn(
    device: VkHandle,
    swapchain: VkNonDispatchableHandle,
    p_allocator: *const AllocationCallbacks,
);

type VkGetSwapchainImagesKHR = unsafe extern "system" fn(
    device: VkHandle,
    swapchain: VkNonDispatchableHandle,
    p_swapchain_image_count: *mut u32,
    p_swapchain_images: *mut VkNonDispatchableHandle,
) -> VkResult;

type VkAcquireNextImageKHR = unsafe extern "system" fn(
    device: VkHandle,
    swapchain: VkNonDispatchableHandle,
    timeout: u64,
    semaphore: VkNonDispatchableHandle,
    fence: VkNonDispatchableHandle,
    p_image_index: *mut u32,
) -> VkResult;

type VkQueuePresentKHR = unsafe extern "system" fn(
    queue: VkHandle,
    p_present_info: *const VkPresentInfoKHR,
) -> VkResult;

impl VkExtension {

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCreateSwapchainKHR.html>"]
    pub fn vk_create_swapchain_khr(
        &self,
        device: &VkHandle,
        create_info: &VkSwapchainCreateInfoKHR,
        swapchain: &mut VkNonDispatchableHandle,
    ) -> VkResult {
        unsafe { (self.vk_create_swapchain_khr)(*device, create_info, ptr::null(), swapchain) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkDestroySwapchainKHR.html>"]
    pub fn vk_destroy_swapchain_khr(&self, device: &VkHandle, swapchain: VkNonDispatchableHandle) {
        unsafe { (self.vk_destroy_swapchain_khr)(*device, swapchain, ptr::null()) }
    }

    /// Ajoute à `swapchain_images` les images du swapchain. Elles sont détruites avec lui.
    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkGetSwapchainImagesKHR.html>"]
    pub fn vk_get_swapchain_images_khr(
        &self,
        device: &VkHandle,
        swapchain: VkNonDispatchableHandle,
        swapchain_images: &mut Vec<VkNonDispatchableHandle>,
    ) -> VkResult {
        let result = two_step_call(|count, data| unsafe {
            (self.vk_get_swapchain_images_khr)(*device, swapchain, count, data)
        });

        match result {
            Ok(images) => {
                swapchain_images.extend(images);
                VkResult::VK_SUCCESS
            }
            Err(error) => error,
        }
    }

    /// `semaphore` ou `fence` peut être nul, mais pas les deux.
    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkAcquireNextImageKHR.html>"]
    pub fn vk_acquire_next_image_khr(
        &self,
        device: &VkHandle,
        swapchain: VkNonDispatchableHandle,
        timeout: u64,
        semaphore: VkNonDispatchableHandle,
        fence: VkNonDispatchableHandle,
        image_index: &mut u32,
    ) -> VkResult {
        unsafe { (self.vk_acquire_next_image_khr)(*device, swapchain, timeout, semaphore, fence, image_index) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkQueuePresentKHR.html>"]
    pub fn vk_queue_present_khr(&self, queue: &VkHandle, present_info: &VkPresentInfoKHR) -> VkResult {
        unsafe { (self.vk_queue_present_khr)(*queue, present_info) }
    }

}
