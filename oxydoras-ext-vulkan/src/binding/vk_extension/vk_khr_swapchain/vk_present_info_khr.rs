use std::ffi::c_void;
use std::marker::PhantomData;
use crate::binding::vk_chain::{VkExtends, chain_next};
use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;

/// `p_results` reste nul : avec un seul swapchain, le résultat de `vk_queue_present_khr` suffit.
#[repr(C)]
#[derive(Debug)]
pub struct VkPresentInfoKHR<'a> {
    pub s_type: VkInfoStructureType,
    p_next: *const c_void,
    wait_semaphore_count: u32,
    p_wait_semaphores: *const VkNonDispatchableHandle,
    swapchain_count: u32,
    p_swapchains: *const VkNonDispatchableHandle,
    p_image_indices: *const u32,
    p_results: *mut i32,
    _marker: PhantomData<&'a ()>,
}

impl<'a> VkPresentInfoKHR<'a> {
    pub fn wait_semaphores(mut self, semaphores: &'a [VkNonDispatchableHandle]) -> Self {
        self.wait_semaphore_count = semaphores.len() as _;
        self.p_wait_semaphores = semaphores.as_ptr();
        self
    }

    /// Swapchains à présenter, chacun avec l'index de son image.
    ///
    /// # Panics
    /// Si les deux slices n'ont pas la même longueur : Vulkan lirait au-delà de la plus courte.
    pub fn swapchains(mut self, swapchains: &'a [VkNonDispatchableHandle], image_indices: &'a [u32]) -> Self {
        assert_eq!(swapchains.len(), image_indices.len(), "il faut un index d'image par swapchain");
        self.swapchain_count = swapchains.len() as _;
        self.p_swapchains = swapchains.as_ptr();
        self.p_image_indices = image_indices.as_ptr();
        self
    }

    /// Ajoute une extension à la chaîne `p_next`.
    pub fn push_next<T: VkExtends<Self>>(mut self, next: &'a mut T) -> Self {
        self.p_next = chain_next::<Self, T>(self.p_next, next);
        self
    }
}

impl Default for VkPresentInfoKHR<'_> {
    fn default() -> Self {
        VkPresentInfoKHR {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_PRESENT_INFO_KHR,
            p_next: std::ptr::null(),
            wait_semaphore_count: 0,
            p_wait_semaphores: std::ptr::null(),
            swapchain_count: 0,
            p_swapchains: std::ptr::null(),
            p_image_indices: std::ptr::null(),
            p_results: std::ptr::null_mut(),
            _marker: PhantomData,
        }
    }
}
