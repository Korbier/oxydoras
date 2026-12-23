pub mod swap_chain_selector;
pub mod swap_chain_support_details;

use std::sync::Arc;
use crate::binding::vk_vulkan_1_0::vk_constants::VkFormat;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_types::VkExtent2D;
use crate::errors::vk_error::VkError;
use crate::toolkit::context::device::Device;
use crate::toolkit::swap_chain::swap_chain_selector::SwapChainSelector;
use crate::toolkit::swap_chain::swap_chain_support_details::SwapChainSupportDetails;
use crate::wrappers::surface::RawSurface;
use crate::wrappers::swap_chain::{RawSwapChain, RawSwapChainDescription};
use crate::wrappers::swap_chain_image::RawSwapChainImage;

#[derive(Clone, Copy, Debug)]
pub struct SwapChainDescription<'a> {
    /// La taille de la fenêtre. Elle ne sert que si la surface n'impose pas la sienne.
    pub width: u32,
    pub height: u32,
    pub vsync: bool,

    /// Le nombre de frames préparées en même temps par le CPU.
    pub frame_count: u32,

    /// Les mêmes familles que dans `DeviceDescription`.
    pub present_queue_family: u32,
    pub graphic_queue_family: u32,

    /// Le swapchain à remplacer, par exemple après un changement de taille de la fenêtre. Il ne peut servir qu'une
    /// fois, même si la création du nouveau échoue : ensuite, `new` renvoie `VkError::SwapChainAlreadyReplaced`. Après un
    /// échec, réessayer avec `None`. `SwapChainZeroExtent` fait exception : l'ancien peut encore servir. Le garder tant que le GPU utilise ses images.
    pub old_swap_chain: Option<&'a SwapChain>,
}

/// Un swapchain adapté à la surface, et une vue par image.
#[derive(Debug)]
pub struct SwapChain {
    raw_swap_chain: Arc<RawSwapChain>,
    images: Vec<RawSwapChainImage>,
    details: SwapChainSupportDetails,
}

impl SwapChain {
    /// Renvoie `VkError::SwapChainZeroExtent` tant que la fenêtre est réduite : attendre qu'elle soit rouverte.
    pub fn new(device: &Device, surface: &Arc<RawSurface>, description: &SwapChainDescription) -> Result<Self, VkError> {
        let details = SwapChainSupportDetails::new(device.physical_device(), surface)?;

        let raw_description = RawSwapChainDescription {
            surface_format: SwapChainSelector::select_surface_format(&details)?,
            present_mode: SwapChainSelector::select_present_mode(&details, description.vsync),
            image_extent: SwapChainSelector::select_extent(&details, description.width, description.height)?,
            min_image_count: SwapChainSelector::select_image_count(&details, description.frame_count),
            pre_transform: details.capabilities.current_transform,
            composite_alpha: SwapChainSelector::select_composite_alpha(&details),
            old_swapchain: description.old_swap_chain.map(|swap_chain| &*swap_chain.raw_swap_chain),
            present_queue_family: description.present_queue_family,
            graphic_queue_family: description.graphic_queue_family,
        };
        let raw_swap_chain = Arc::new(RawSwapChain::new(device.raw(), surface, &raw_description)?);

        // En cas d'erreur, `Drop` détruit les vues déjà créées et le swapchain.
        let images = (0..raw_swap_chain.images().len()).map(|index| RawSwapChainImage::new(&raw_swap_chain, index)).collect::<Result<Vec<_>, _>>()?;

        Ok(Self { raw_swap_chain, images, details })
    }

    pub fn raw_swap_chain(&self) -> &RawSwapChain {
        &self.raw_swap_chain
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.raw_swap_chain.handle()
    }

    /// Ce que la surface acceptait à la création de ce swapchain.
    pub fn details(&self) -> &SwapChainSupportDetails {
        &self.details
    }

    /// `image_index` est donné par `vkAcquireNextImageKHR`.
    pub fn image(&self, image_index: usize) -> &RawSwapChainImage {
        &self.images[image_index]
    }

    pub fn images(&self) -> &[RawSwapChainImage] {
        &self.images
    }

    /// La taille réelle des images, parfois différente de celle demandée.
    pub fn extent2d(&self) -> VkExtent2D {
        self.raw_swap_chain.image_extent
    }

    pub fn swap_chain_image_count(&self) -> u32 {
        self.raw_swap_chain.image_count()
    }

    pub fn format(&self) -> VkFormat {
        self.raw_swap_chain.surface_format.format
    }
}
