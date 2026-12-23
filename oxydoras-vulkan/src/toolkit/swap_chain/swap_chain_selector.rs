use crate::binding::vk_extension::vk_khr_surface::vk_surface_format_khr::VkSurfaceFormatKHR;
use crate::binding::vk_extension::vk_khr_surface::vk_types::{VkColorSpaceKHR, VkPresentModeKHR};
use crate::binding::vk_vulkan_1_0::vk_constants::{VkFormat};
use crate::binding::vk_vulkan_1_0::vk_types::VkExtent2D;
use crate::errors::vk_error::VkError;
use crate::engine::swapchain::swap_chain_support_details::SwapChainSupportDetails;

pub struct SwapChainSelector;

impl SwapChainSelector {

    pub fn select_surface_format(swap_chain_support_details: &SwapChainSupportDetails,) -> Result<VkSurfaceFormatKHR, VkError> {
        swap_chain_support_details
            .formats
            .iter()
            .find(|surface_format| {
                surface_format.format == VkFormat::VK_FORMAT_B8G8R8A8_SRGB
                && surface_format.color_space == VkColorSpaceKHR::VK_COLOR_SPACE_SRGB_NONLINEAR_KHR
            })
            .cloned()
            .ok_or(VkError::SwapChainNoSuitableSurfaceFormat)
    }

    pub fn select_present_mode(swap_chain_support_details: &SwapChainSupportDetails, vsync: bool,) -> Result<VkPresentModeKHR, VkError> {

        let present_modes = &swap_chain_support_details.present_modes;

        Ok(
            if vsync {
                if present_modes.contains(&VkPresentModeKHR::VK_PRESENT_MODE_FIFO_RELAXED_KHR) {
                    VkPresentModeKHR::VK_PRESENT_MODE_FIFO_RELAXED_KHR
                } else {
                    VkPresentModeKHR::VK_PRESENT_MODE_FIFO_KHR
                }
            } else {
                if present_modes.contains(&VkPresentModeKHR::VK_PRESENT_MODE_MAILBOX_KHR) {
                    VkPresentModeKHR::VK_PRESENT_MODE_MAILBOX_KHR
                }
                else if present_modes.contains(&VkPresentModeKHR::VK_PRESENT_MODE_IMMEDIATE_KHR) {
                    VkPresentModeKHR::VK_PRESENT_MODE_IMMEDIATE_KHR
                }
                else {
                    VkPresentModeKHR::VK_PRESENT_MODE_FIFO_KHR
                }
            }
        )

    }

    pub fn select_extent(swap_chain_support_details: &SwapChainSupportDetails, width: u32, height: u32) -> VkExtent2D {
        if swap_chain_support_details.capabilities.current_extent.width() != u32::MAX {
            swap_chain_support_details.capabilities.current_extent
        } else {
            VkExtent2D::new(
                width.clamp(
                    swap_chain_support_details.capabilities.min_image_extent.width(),
                    swap_chain_support_details.capabilities.max_image_extent.width(),
                ),
                height.clamp(
                    swap_chain_support_details.capabilities.min_image_extent.height(),
                    swap_chain_support_details.capabilities.max_image_extent.height(),
                ),
            )
        }
    }

    pub fn select_image_count(swap_chain_support_details: &SwapChainSupportDetails, requested_frame_count: u32) -> u32 {
        // Request frames_in_flight + 3 images: the WSI/DWM layer on Windows holds
        // several images internally (display queue + compositor), so +1 is not enough.
        // Empirically, +3 ensures the pre-acquire always finds a free image immediately.
        let desired = (requested_frame_count + 3).max(swap_chain_support_details.capabilities.min_image_count + 3);
        if swap_chain_support_details.capabilities.max_image_count > 0 && desired > swap_chain_support_details.capabilities.max_image_count {
            swap_chain_support_details.capabilities.max_image_count
        } else {
            desired
        }
    }

}