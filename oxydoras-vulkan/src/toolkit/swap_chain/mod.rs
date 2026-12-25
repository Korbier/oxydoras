pub mod swap_chain_image;
pub mod swap_chain_selector;
pub mod swap_chain_support_details;

use std::sync::Arc;
use crate::binding::vk_vulkan_1_0::vk_constants::{VkFormat, VkResult};
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_types::VkExtent2D;
use crate::errors::vk_error::VkError;
use crate::toolkit::context::device::Device;
use crate::toolkit::swap_chain::swap_chain_image::SwapChainImage;
use crate::toolkit::swap_chain::swap_chain_selector::SwapChainSelector;
use crate::toolkit::swap_chain::swap_chain_support_details::SwapChainSupportDetails;
use crate::toolkit::context::surface::Surface;
use crate::toolkit::sync::semaphore::Semaphore;
use crate::wrappers::{RawSurface, RawSwapChain, RawSwapChainDescription};

#[derive(Clone, Copy, Debug)]
pub struct SwapChainDescription<'a> {
    /// La taille de la fenêtre. Elle ne sert que si la surface n'impose pas la sienne.
    pub width: u32,
    pub height: u32,
    pub vsync: bool,

    /// Le nombre de frames préparées en même temps par le CPU. Le swapchain a plus d'images : voir `swap_chain_image_count`.
    pub frame_count: u32,

    /// Le swapchain à remplacer. `SwapChain::recreate` s'en charge, sauf pour garder l'ancien plus longtemps. Il ne peut servir qu'une
    /// fois, même si la création du nouveau échoue : ensuite, `new` renvoie `VkError::SwapChainAlreadyReplaced`. Après un
    /// échec, réessayer avec `None`. `SwapChainZeroExtent` fait exception : l'ancien peut encore servir. Le garder tant que le GPU utilise ses images.
    pub old_swap_chain: Option<&'a SwapChain>,
}

/// Un swapchain adapté à la surface, et une vue par image.
#[derive(Debug)]
pub struct SwapChain {
    raw_swap_chain: Arc<RawSwapChain>,
    images: Vec<SwapChainImage>,
    details: SwapChainSupportDetails,
    vsync: bool,
    frame_count: u32,
}

impl SwapChain {
    /// Renvoie `VkError::SwapChainZeroExtent` tant que la fenêtre est réduite : attendre qu'elle soit rouverte.
    pub fn new(device: &Device, surface: &Surface, description: &SwapChainDescription) -> Result<Self, VkError> {
        Self::with_raw_surface(device, surface.raw_surface(), description)
    }

    /// `recreate` ne connaît que la surface gardée par l'ancien swapchain.
    fn with_raw_surface(device: &Device, surface: &Arc<RawSurface>, description: &SwapChainDescription) -> Result<Self, VkError> {
        let details = SwapChainSupportDetails::with_raw_surface(device.physical_device(), surface)?;

        let raw_description = RawSwapChainDescription {
            surface_format: SwapChainSelector::select_surface_format(&details)?,
            present_mode: SwapChainSelector::select_present_mode(&details, description.vsync),
            image_extent: SwapChainSelector::select_extent(&details, description.width, description.height)?,
            min_image_count: SwapChainSelector::select_image_count(&details, description.frame_count),
            pre_transform: details.capabilities.current_transform,
            composite_alpha: SwapChainSelector::select_composite_alpha(&details),
            old_swapchain: description.old_swap_chain.map(|swap_chain| &*swap_chain.raw_swap_chain),
            queue_families: &[device.graphic_queue().queue_family_index(), device.present_queue().queue_family_index()],
        };
        let raw_swap_chain = Arc::new(RawSwapChain::new(device.raw(), surface, &raw_description)?);

        // En cas d'erreur, `Drop` détruit les vues déjà créées et le swapchain.
        let images = (0..raw_swap_chain.images().len()).map(|index| SwapChainImage::new(&raw_swap_chain, index)).collect::<Result<Vec<_>, _>>()?;

        Ok(Self { raw_swap_chain, images, details, vsync: description.vsync, frame_count: description.frame_count })
    }

    /// Remplace le swapchain, par exemple après un changement de taille de la fenêtre. Les autres réglages ne changent pas.
    ///
    /// Attend que le GPU ait tout terminé, puis détruit l'ancien. `device` est celui qui a servi à le créer.
    ///
    /// Renvoie `VkError::SwapChainZeroExtent` tant que la fenêtre est réduite : arrêter de dessiner, et réessayer quand elle est
    /// rouverte. Après n'importe quelle erreur, `self` reste utilisable, et `acquire` demande si besoin de le recréer.
    pub fn recreate(&mut self, device: &Device, width: u32, height: u32) -> Result<(), VkError> {
        device.wait_idle()?;

        let description = SwapChainDescription {
            width,
            height,
            vsync: self.vsync,
            frame_count: self.frame_count,
            // Déjà remplacé si un appel précédent a échoué en route : Vulkan n'en veut plus.
            old_swap_chain: (!self.raw_swap_chain.is_replaced()).then_some(&*self),
        };
        *self = Self::with_raw_surface(device, self.raw_swap_chain.surface(), &description)?;
        Ok(())
    }

    /// Demande la prochaine image où dessiner. `None` : le swapchain ne convient plus à la fenêtre, il faut le recréer et
    /// recommencer, sans rien envoyer au GPU, car `semaphore` ne sera pas signalé.
    ///
    /// L'image n'est pas encore libre au retour : `semaphore` sera signalé quand elle le sera. Le `submit` qui dessine doit
    /// l'attendre à l'étape `COLOR_ATTACHMENT_OUTPUT`. Il en faut un par frame en vol, qu'aucun envoi en cours n'attend encore.
    /// Présenter chaque image acquise : sinon le swapchain finit par ne plus en avoir, et l'attente ne se termine pas.
    pub fn acquire(&self, semaphore: &Semaphore) -> Result<Option<usize>, VkError> {
        if self.raw_swap_chain.is_replaced() {
            return Ok(None);
        }

        let device = self.raw_swap_chain.device();
        let mut image_index = 0;
        // SAFETY: le device, le swapchain et le sémaphore sont valides pendant l'appel. L'état du sémaphore revient à l'appelant,
        // voir au-dessus.
        match unsafe { device.vulkan().khr_swapchain()?.vk_acquire_next_image_khr(&device.handle(), self.handle(), u64::MAX, semaphore.handle(), VkNonDispatchableHandle::null(), &mut image_index) } {
            // SUBOPTIMAL : l'image est acquise et reste utilisable. La présentation demandera de recréer le swapchain.
            VkResult::VK_SUCCESS | VkResult::VK_SUBOPTIMAL_KHR => Ok(Some(image_index as usize)),
            VkResult::VK_ERROR_OUT_OF_DATE_KHR => Ok(None),
            error => Err(error.into()),
        }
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

    /// `image_index` est donné par `acquire`.
    pub fn image(&self, image_index: usize) -> &SwapChainImage {
        &self.images[image_index]
    }

    pub fn images(&self) -> &[SwapChainImage] {
        &self.images
    }

    /// La taille réelle des images, parfois différente de celle demandée.
    pub fn extent2d(&self) -> VkExtent2D {
        self.raw_swap_chain.image_extent()
    }

    /// Le nombre d'images du swapchain, plus grand que le nombre de frames en vol. Dimensionner ce qui dépend des frames avec
    /// `SwapChainDescription::frame_count`, pas avec lui.
    pub fn swap_chain_image_count(&self) -> u32 {
        self.raw_swap_chain.image_count()
    }

    pub fn format(&self) -> VkFormat {
        self.raw_swap_chain.surface_format().format
    }
}
