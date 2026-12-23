use crate::binding::vk_extension::vk_khr_display::vk_flags::VkSurfaceTransformFlagsKHR;
use crate::binding::vk_extension::vk_khr_surface::vk_flags::VkCompositeAlphaFlagsKHR;
use crate::binding::vk_extension::vk_khr_surface::vk_surface_format_khr::VkSurfaceFormatKHR;
use crate::binding::vk_extension::vk_khr_surface::vk_types::VkPresentModeKHR;
use crate::binding::vk_extension::vk_khr_swapchain::vk_swapchain_create_info_khr::VkSwapchainCreateInfoKHR;
use crate::binding::vk_vulkan_1_0::vk_types::VkSharingMode;
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::binding::vk_vulkan_1_0::vk_flags::VkImageUsageFlags;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_types::{VkBool32, VkExtent2D};
use crate::errors::vk_error::VkError;
use crate::wrappers::device::RawDevice;
use crate::wrappers::surface::RawSurface;
use std::sync::Arc;

#[derive(Debug, Clone, Copy)]
pub struct RawSwapChainDescription {
    pub surface_format: VkSurfaceFormatKHR,
    pub present_mode: VkPresentModeKHR,
    pub image_extent: VkExtent2D,
    pub image_count: u32,

    pub queue_present_family: u32,
    pub queue_graphic_family: u32,
}

#[derive(Debug)]
pub struct RawSwapChain {
    pub(crate) vk_handle: VkNonDispatchableHandle,
    device: Arc<RawDevice>,
    /// Vulkan demande que la surface survive au swapchain.
    _surface: Arc<RawSurface>,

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
impl RawSwapChain {
    pub fn new(device: &Arc<RawDevice>, surface: &Arc<RawSurface>, description: &RawSwapChainDescription) -> Result<Self, VkError> {
        let queue_family_indices = [description.queue_graphic_family, description.queue_present_family];

        let mut swap_chain_create_info = VkSwapchainCreateInfoKHR::default()
            .surface(surface.vk_handle)
            .min_image_count(description.image_count)
            .image_format(description.surface_format.format)
            .image_color_space(description.surface_format.color_space)
            .image_extent(description.image_extent)
            .image_usage(VkImageUsageFlags::VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT)
            .pre_transform(VkSurfaceTransformFlagsKHR::VK_SURFACE_TRANSFORM_IDENTITY_BIT_KHR)
            .composite_alpha(VkCompositeAlphaFlagsKHR::VK_COMPOSITE_ALPHA_OPAQUE_BIT_KHR)
            .present_mode(description.present_mode)
            .clipped(VkBool32::VK_TRUE);

        if description.queue_graphic_family != description.queue_present_family {
            swap_chain_create_info = swap_chain_create_info.image_sharing_mode(VkSharingMode::VK_SHARING_MODE_CONCURRENT).queue_family_indices(&queue_family_indices);
        }

        let mut vk_handle = VkNonDispatchableHandle::default();
        let result = device.vulkan().khr_swapchain()?.vk_create_swapchain_khr(&device.vk_handle, &swap_chain_create_info, &mut vk_handle);
        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        Ok(Self {
            vk_handle,
            device: Arc::clone(device),
            _surface: Arc::clone(surface),
            surface_format: description.surface_format,
            present_mode: description.present_mode,
            image_extent: description.image_extent,
            image_count: description.image_count,
        })
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle
    }
}

impl Drop for RawSwapChain {
    fn drop(&mut self) {
        // Toujours `Ok` ici : `new` s'en est déjà servi, sur le même device.
        if let Ok(khr_swapchain) = self.device.vulkan().khr_swapchain() {
            khr_swapchain.vk_destroy_swapchain_khr(&self.device.vk_handle, self.vk_handle);
        }
    }
}

//Public
impl RawSwapChain {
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

    pub fn fetch_images(&self) -> Result<Vec<VkNonDispatchableHandle>, VkError> {
        Ok(self.device.vulkan().khr_swapchain()?.vk_get_swapchain_images_khr(&self.device.vk_handle, self.handle())?)
    }
}
