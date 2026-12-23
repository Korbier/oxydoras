use crate::binding::vk_extension::vk_khr_surface::vk_flags::VkCompositeAlphaFlagsKHR;
use crate::binding::vk_extension::vk_khr_surface::vk_surface_format_khr::VkSurfaceFormatKHR;
use crate::binding::vk_extension::vk_khr_surface::vk_types::{VkColorSpaceKHR, VkPresentModeKHR};
use crate::binding::vk_vulkan_1_0::vk_constants::VkFormat;
use crate::binding::vk_vulkan_1_0::vk_types::VkExtent2D;
use crate::errors::vk_error::VkError;
use crate::toolkit::swap_chain::swap_chain_support_details::SwapChainSupportDetails;

pub struct SwapChainSelector;

impl SwapChainSelector {
    /// Un format sRGB si possible, pour que le GPU convertisse lui-même les couleurs des shaders.
    ///
    /// Sinon `UNORM`, sans conversion : l'image est alors trop sombre, sauf si le shader convertit lui-même.
    /// `SwapChain::format` donne le format choisi.
    pub fn select_surface_format(swap_chain_support_details: &SwapChainSupportDetails) -> Result<VkSurfaceFormatKHR, VkError> {
        [VkFormat::VK_FORMAT_B8G8R8A8_SRGB, VkFormat::VK_FORMAT_R8G8B8A8_SRGB, VkFormat::VK_FORMAT_B8G8R8A8_UNORM, VkFormat::VK_FORMAT_R8G8B8A8_UNORM]
            .into_iter()
            .map(|format| VkSurfaceFormatKHR { format, color_space: VkColorSpaceKHR::VK_COLOR_SPACE_SRGB_NONLINEAR_KHR })
            .find(|surface_format| swap_chain_support_details.formats.contains(surface_format))
            .ok_or(VkError::SwapChainNoSuitableSurfaceFormat)
    }

    /// `FIFO` est garanti partout. `FIFO_RELAXED` ne convient pas à la vsync : il déchire l'image quand elle arrive en
    /// retard.
    pub fn select_present_mode(swap_chain_support_details: &SwapChainSupportDetails, vsync: bool) -> VkPresentModeKHR {
        let present_modes = &swap_chain_support_details.present_modes;

        if vsync {
            VkPresentModeKHR::VK_PRESENT_MODE_FIFO_KHR
        } else if present_modes.contains(&VkPresentModeKHR::VK_PRESENT_MODE_MAILBOX_KHR) {
            VkPresentModeKHR::VK_PRESENT_MODE_MAILBOX_KHR
        } else if present_modes.contains(&VkPresentModeKHR::VK_PRESENT_MODE_IMMEDIATE_KHR) {
            VkPresentModeKHR::VK_PRESENT_MODE_IMMEDIATE_KHR
        } else {
            VkPresentModeKHR::VK_PRESENT_MODE_FIFO_KHR
        }
    }

    /// La taille imposée par la surface, ou `width` et `height` si elle laisse le choix (`u32::MAX`).
    pub fn select_extent(swap_chain_support_details: &SwapChainSupportDetails, width: u32, height: u32) -> Result<VkExtent2D, VkError> {
        let capabilities = &swap_chain_support_details.capabilities;

        let extent = if capabilities.current_extent.width() != u32::MAX {
            capabilities.current_extent
        } else if width == 0 || height == 0 {
            // Avant `clamp`, qui la remplacerait par la taille minimale.
            VkExtent2D::new(0, 0)
        } else {
            VkExtent2D::new(width.clamp(capabilities.min_image_extent.width(), capabilities.max_image_extent.width()), height.clamp(capabilities.min_image_extent.height(), capabilities.max_image_extent.height()))
        };

        // Fenêtre réduite sous Windows : Vulkan refuse un swapchain sans surface.
        if extent.width() == 0 || extent.height() == 0 {
            return Err(VkError::SwapChainZeroExtent);
        }

        Ok(extent)
    }

    /// Opaque si possible, sinon le premier mode que la surface accepte.
    pub fn select_composite_alpha(swap_chain_support_details: &SwapChainSupportDetails) -> VkCompositeAlphaFlagsKHR {
        [
            VkCompositeAlphaFlagsKHR::VK_COMPOSITE_ALPHA_OPAQUE_BIT_KHR,
            VkCompositeAlphaFlagsKHR::VK_COMPOSITE_ALPHA_INHERIT_BIT_KHR,
            VkCompositeAlphaFlagsKHR::VK_COMPOSITE_ALPHA_PRE_MULTIPLIED_BIT_KHR,
            VkCompositeAlphaFlagsKHR::VK_COMPOSITE_ALPHA_POST_MULTIPLIED_BIT_KHR,
        ]
        .into_iter()
        .find(|mode| swap_chain_support_details.capabilities.supported_composite_alpha.contains(*mode))
        .unwrap_or(VkCompositeAlphaFlagsKHR::VK_COMPOSITE_ALPHA_OPAQUE_BIT_KHR)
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
