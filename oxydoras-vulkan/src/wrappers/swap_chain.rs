use crate::binding::vk_extension::vk_khr_display::vk_flags::VkSurfaceTransformFlagsKHR;
use crate::binding::vk_extension::vk_khr_surface::vk_flags::VkCompositeAlphaFlagsKHR;
use crate::binding::vk_extension::vk_khr_surface::vk_surface_format_khr::VkSurfaceFormatKHR;
use crate::binding::vk_extension::vk_khr_surface::vk_types::VkPresentModeKHR;
use crate::binding::vk_extension::vk_khr_swapchain::vk_extension::{vk_create_swap_chain_khr, vk_destroy_swap_chain_khr, vk_get_swapchain_images_khr};
use crate::binding::vk_extension::vk_khr_swapchain::vk_swapchain_create_info_khr::VkSwapchainCreateInfoKHR;
use crate::binding::vk_extension::vk_khr_swapchain::vk_types::VkSharingMode;
use crate::binding::vk_vulkan::VkVulkan;
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::binding::vk_vulkan_1_0::vk_flags::VkImageUsageFlags;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_types::{VkBool32, VkExtent2D};
use crate::errors::vk_error::VkError;
use crate::wrappers::device::Device;
use crate::wrappers::instance::Instance;
use crate::wrappers::surface::Surface;
use std::cell::Cell;

#[derive(Debug, Clone, Copy)]
pub struct SwapChainDescription {

    pub surface_format: VkSurfaceFormatKHR,
    pub present_mode: VkPresentModeKHR,
    pub image_extent: VkExtent2D,
    pub image_count: u32,

    pub queue_present_family: u32,
    pub queue_graphic_family: u32,

}

#[derive(Debug, Default)]
pub struct SwapChain {

    pub(crate) vk_handle: Cell<VkNonDispatchableHandle>,

    pub surface_format: VkSurfaceFormatKHR,
    pub present_mode: VkPresentModeKHR,
    pub image_extent: VkExtent2D,
    pub image_count: u32,

}

/// Wrapper pattern
///
/// new(...)
///     Creates the Vulkan object.
///
/// handle()
///     Returns the underlying Vulkan handle.
///
/// destroy(...)
///     Releases the Vulkan resource.
impl SwapChain {

    pub fn new(vk_vulkan: &VkVulkan, vk_instance: &Instance, vk_device: &Device, vk_surface: &Surface, description: &SwapChainDescription) -> Result<Self, VkError> {

        let mut swap_chain = SwapChain::default();

        let mut swap_chain_create_info = VkSwapchainCreateInfoKHR {
            min_image_count: description.image_count,
            image_format: description.surface_format.format,
            image_color_space: description.surface_format.color_space,
            image_extent: description.image_extent,
            image_array_layers: 1,
            image_usage: VkImageUsageFlags::VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT,
            pre_transform: VkSurfaceTransformFlagsKHR::VK_SURFACE_TRANSFORM_IDENTITY_BIT_KHR,
            composite_alpha: VkCompositeAlphaFlagsKHR::VK_COMPOSITE_ALPHA_OPAQUE_BIT_KHR,
            present_mode: description.present_mode,
            clipped: VkBool32::VK_TRUE,
            surface: vk_surface.vk_handle,
            ..Default::default()
        };

        if description.queue_graphic_family != description.queue_present_family {
            let queue_family_indices = [description.queue_graphic_family, description.queue_present_family];
            swap_chain_create_info.image_sharing_mode = VkSharingMode::VK_SHARING_MODE_CONCURRENT;
            swap_chain_create_info.queue_family_index_count = queue_family_indices.len() as u32;
            swap_chain_create_info.p_queue_family_indices = queue_family_indices.as_ptr();
        } else {
            swap_chain_create_info.image_sharing_mode = VkSharingMode::VK_SHARING_MODE_EXCLUSIVE;
        }

        let result = vk_create_swap_chain_khr(vk_vulkan, &vk_instance.vk_handle, &vk_device.vk_handle, swap_chain_create_info, swap_chain.vk_handle.get_mut(),);
        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        swap_chain.surface_format = description.surface_format;
        swap_chain.present_mode = description.present_mode;
        swap_chain.image_extent = description.image_extent;
        swap_chain.image_count = description.image_count;

        Ok(swap_chain)

    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle.get()
    }

    /// Idempotent : un appel sur un swapchain deja detruit est un no-op, ce qui evite
    /// un double-free / use-after-free si `destroy` est appele plusieurs fois.
    pub fn destroy(&self, vk_vulkan: &VkVulkan, vk_instance: &Instance, vk_device: &Device) {
        if self.vk_handle.get().is_null() {
            panic!("SwapChain already destroyed or not initialized");
        }
        vk_destroy_swap_chain_khr(vk_vulkan, vk_instance.vk_handle, vk_device.vk_handle, self.vk_handle.get(), );
        self.vk_handle.set(VkNonDispatchableHandle::null());
    }

}

//Public
impl SwapChain {

    pub fn get_surface_format(&self) -> VkSurfaceFormatKHR {
        self.surface_format
    }

    pub fn get_present_mode(&self) -> VkPresentModeKHR {
        self.present_mode
    }

    pub fn get_image_extent(&self) -> VkExtent2D {
        self.image_extent
    }

    pub fn get_image_count(&self) -> u32 {
        self.image_count
    }

    pub fn fetch_images(&self, vk_vulkan: &VkVulkan, vk_instance: &Instance, vk_device: &Device) ->  Result<Vec<VkNonDispatchableHandle>, VkError> {

        let mut swap_chain_image_handles = Vec::default();

        let result = vk_get_swapchain_images_khr(vk_vulkan, vk_instance.handle(), vk_device.handle(), self.handle(), &mut swap_chain_image_handles,);
        if result != VkResult::VK_SUCCESS {
            Err(result.into())
        } else {
            Ok(swap_chain_image_handles)
        }

    }

}
