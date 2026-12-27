mod image;
mod surface;

pub use image::RawSwapChainImage;
pub use surface::RawSurface;

use crate::binding::vk_extension::vk_khr_display::vk_flags::VkSurfaceTransformFlagsKHR;
use crate::binding::vk_extension::vk_khr_surface::vk_flags::VkCompositeAlphaFlagsKHR;
use crate::binding::vk_extension::vk_khr_surface::vk_surface_format_khr::VkSurfaceFormatKHR;
use crate::binding::vk_extension::vk_khr_surface::vk_types::VkPresentModeKHR;
use crate::binding::vk_extension::vk_khr_swapchain::vk_swapchain_create_info_khr::VkSwapchainCreateInfoKHR;
use crate::binding::vk_vulkan_1_0::vk_types::VkSharingMode;
use crate::binding::vk_vulkan_1_0::vk_flags::VkImageUsageFlags;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_types::{VkBool32, VkExtent2D};
use crate::errors::vk_error::VkError;
use crate::wrappers::RawDevice;
use std::cell::Cell;
use std::sync::Arc;

#[derive(Debug, Clone, Copy)]
pub struct RawSwapChainDescription<'a> {
    pub surface_format: VkSurfaceFormatKHR,
    pub present_mode: VkPresentModeKHR,
    pub image_extent: VkExtent2D,

    /// Le pilote peut en créer plus : `RawSwapChain::images` donne celles qui existent.
    pub min_image_count: u32,

    /// En général `current_transform` de la surface : l'écran n'a alors rien à tourner lui-même.
    pub pre_transform: VkSurfaceTransformFlagsKHR,

    /// Une des valeurs de `supported_composite_alpha` de la surface. `OPAQUE` pour une fenêtre sans transparence.
    pub composite_alpha: VkCompositeAlphaFlagsKHR,

    /// Le swapchain à remplacer, par exemple après un changement de taille de la fenêtre. Il ne peut servir qu'une
    /// fois, même si la création du nouveau échoue : ensuite, `new` renvoie `VkError::SwapChainAlreadyReplaced`, et il ne
    /// donne plus de nouvelle image. Après un échec, réessayer avec `None`. Le garder tant que le GPU utilise ses images.
    pub old_swapchain: Option<&'a RawSwapChain>,

    /// Les familles qui se servent des images, dans n'importe quel ordre. S'il y en a plusieurs, les images sont partagées entre
    /// elles (`CONCURRENT`). Les doublons sont ignorés.
    pub queue_families: &'a [u32],
}

#[derive(Debug)]
pub struct RawSwapChain {
    vk_handle: VkNonDispatchableHandle,
    device: Arc<RawDevice>,
    /// Vulkan demande que la surface survive au swapchain.
    surface: Arc<RawSurface>,

    surface_format: VkSurfaceFormatKHR,
    present_mode: VkPresentModeKHR,
    image_extent: VkExtent2D,

    /// Elles appartiennent au swapchain, qui les détruit avec lui.
    images: Vec<VkNonDispatchableHandle>,

    /// Vrai dès qu'il a servi d'`old_swapchain`.
    replaced: Cell<bool>,
}

impl RawSwapChain {
    pub fn new(device: &Arc<RawDevice>, surface: &Arc<RawSurface>, description: &RawSwapChainDescription) -> Result<Self, VkError> {
        let queue_families = RawDevice::unique_queue_families(description.queue_families);

        let mut swap_chain_create_info = VkSwapchainCreateInfoKHR::default()
            .surface(surface.handle())
            .min_image_count(description.min_image_count)
            .image_format(description.surface_format.format)
            .image_color_space(description.surface_format.color_space)
            .image_extent(description.image_extent)
            .image_usage(VkImageUsageFlags::VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT)
            .pre_transform(description.pre_transform)
            .composite_alpha(description.composite_alpha)
            .present_mode(description.present_mode)
            .clipped(VkBool32::VK_TRUE)
            .old_swapchain(description.old_swapchain.map(RawSwapChain::handle).unwrap_or_default());

        if queue_families.len() > 1 {
            swap_chain_create_info = swap_chain_create_info.image_sharing_mode(VkSharingMode::VK_SHARING_MODE_CONCURRENT).queue_family_indices(&queue_families);
        }

        let khr_swapchain = device.vulkan().khr_swapchain()?;

        // Vulkan retire l'ancien swapchain dès l'appel, même si la création échoue.
        if description.old_swapchain.is_some_and(|old_swapchain| old_swapchain.replaced.replace(true)) {
            return Err(VkError::SwapChainAlreadyReplaced);
        }

        let mut vk_handle = VkNonDispatchableHandle::default();
        // SAFETY: le device est valide, et la description ne contient que des données qui vivent jusqu'à la fin de l'appel.
        unsafe { khr_swapchain.vk_create_swapchain_khr(&device.handle(), &swap_chain_create_info, &mut vk_handle) }.into_result()?;

        // Dès maintenant dans la struct : si la lecture des images échoue, `Drop` détruit le swapchain.
        let mut swap_chain = Self {
            vk_handle,
            device: Arc::clone(device),
            surface: Arc::clone(surface),
            surface_format: description.surface_format,
            present_mode: description.present_mode,
            image_extent: description.image_extent,
            images: Vec::new(),
            replaced: Cell::new(false),
        };
        // SAFETY: le swapchain vient d'être créé, avec ce device.
        swap_chain.images = unsafe { khr_swapchain.vk_get_swapchain_images_khr(&device.handle(), vk_handle) }?;

        Ok(swap_chain)
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle
    }
}

impl Drop for RawSwapChain {
    fn drop(&mut self) {
        // Toujours `Ok` ici : `new` s'en est déjà servi, sur le même device.
        if let Ok(khr_swapchain) = self.device.vulkan().khr_swapchain() {
            // SAFETY: le handle vient de `new`, et `Drop` ne passe qu'une fois. Le GPU ne doit plus s'en servir : voir `wrappers`.
            unsafe { khr_swapchain.vk_destroy_swapchain_khr(&self.device.handle(), self.vk_handle) };
        }
    }
}

//Public
impl RawSwapChain {
    pub(crate) fn device(&self) -> &Arc<RawDevice> {
        &self.device
    }

    pub(crate) fn surface(&self) -> &Arc<RawSurface> {
        &self.surface
    }

    /// Vrai s'il a servi d'`old_swapchain` : il ne donne plus d'image, et ne peut pas être remplacé une seconde fois.
    pub fn is_replaced(&self) -> bool {
        self.replaced.get()
    }

    pub fn surface_format(&self) -> VkSurfaceFormatKHR {
        self.surface_format
    }

    pub fn present_mode(&self) -> VkPresentModeKHR {
        self.present_mode
    }

    pub fn image_extent(&self) -> VkExtent2D {
        self.image_extent
    }

    /// Le nombre d'images réellement créées, au moins `min_image_count`.
    pub fn image_count(&self) -> u32 {
        self.images.len() as u32
    }

    /// `vkAcquireNextImageKHR` donne un indice dans cette liste.
    pub fn images(&self) -> &[VkNonDispatchableHandle] {
        &self.images
    }
}
