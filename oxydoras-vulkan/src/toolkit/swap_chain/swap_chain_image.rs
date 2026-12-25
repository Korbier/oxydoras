use std::sync::Arc;
use crate::binding::vk_vulkan_1_0::vk_constants::VkFormat;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::errors::vk_error::VkError;
use crate::toolkit::image_resource::{ImageResource, TrackedLayout};
use crate::toolkit::sync::semaphore::Semaphore;
use crate::wrappers::{RawSwapChain, RawSwapChainImage};

/// Une image du swapchain, sa vue, le suivi de sa disposition et le sémaphore de sa présentation.
#[derive(Debug)]
pub struct SwapChainImage {
    raw_swap_chain_image: RawSwapChainImage,
    present_semaphore: Semaphore,
    format: VkFormat,
    tracked_layout: TrackedLayout,
}

impl SwapChainImage {
    pub(crate) fn new(raw_swap_chain: &Arc<RawSwapChain>, index: usize) -> Result<Self, VkError> {
        Ok(Self {
            raw_swap_chain_image: RawSwapChainImage::new(raw_swap_chain, index)?,
            present_semaphore: Semaphore::with_raw_device(raw_swap_chain.device())?,
            format: raw_swap_chain.surface_format().format,
            tracked_layout: TrackedLayout::undefined(),
        })
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.raw_swap_chain_image.handle()
    }

    pub fn image_view_handle(&self) -> VkNonDispatchableHandle {
        self.raw_swap_chain_image.image_view_handle()
    }

    /// À signaler par le `submit` qui dessine l'image : `Queue::present` l'attend.
    ///
    /// Il y en a un par image, pas un par frame : Vulkan ne dit pas quand la présentation a fini de s'en servir, sauf en
    /// redonnant la même image.
    pub fn present_semaphore(&self) -> &Semaphore {
        &self.present_semaphore
    }

    pub fn raw_swap_chain_image(&self) -> &RawSwapChainImage {
        &self.raw_swap_chain_image
    }
}

impl ImageResource for SwapChainImage {
    fn handle(&self) -> VkNonDispatchableHandle {
        self.raw_swap_chain_image.handle()
    }

    fn format(&self) -> VkFormat {
        self.format
    }

    fn layers(&self) -> u32 {
        1
    }

    fn mip_levels(&self) -> u32 {
        1
    }

    fn tracked_layout(&self) -> &TrackedLayout {
        &self.tracked_layout
    }
}
