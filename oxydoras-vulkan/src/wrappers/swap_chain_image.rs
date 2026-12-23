use std::sync::Arc;
use crate::binding::vk_vulkan_1_0::vk_constants::{VkImageViewType, VkResult};
use crate::binding::vk_vulkan_1_0::vk_flags::VkImageAspectFlags;
use crate::binding::vk_vulkan_1_0::vk_image_view_create_info::{VkImageSubresourceRange, VkImageViewCreateInfo};
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::errors::vk_error::VkError;
use crate::wrappers::swap_chain::RawSwapChain;

/// Une image du swapchain et sa vue.
///
/// L'image appartient au swapchain, qui la détruit avec lui : `Drop` ne détruit que la vue. C'est pourquoi ce n'est pas
/// une `RawImage`.
#[derive(Debug)]
pub struct RawSwapChainImage {
    pub(crate) vk_handle: VkNonDispatchableHandle,
    pub(crate) vk_image_view: VkNonDispatchableHandle,

    /// Garde en vie le swapchain, et avec lui l'image et le device.
    swap_chain: Arc<RawSwapChain>,
}

/// Wrapper pattern
///
/// new(...)
///     Creates the Vulkan object.
///
/// handle()
///     Returns the underlying Vulkan handle.
impl RawSwapChainImage {
    /// `index` est la position de l'image dans `RawSwapChain::images`. Panique s'il est trop grand.
    pub fn new(swap_chain: &Arc<RawSwapChain>, index: usize) -> Result<Self, VkError> {
        let vk_handle = swap_chain.images()[index];
        let device = swap_chain.device();

        let range = VkImageSubresourceRange {
            aspect_mask: VkImageAspectFlags::VK_IMAGE_ASPECT_COLOR_BIT,
            layer_count: 1,
            level_count: 1,
            ..Default::default()
        };
        let create_info = VkImageViewCreateInfo::default().image(vk_handle).format(swap_chain.surface_format.format).view_type(VkImageViewType::VK_IMAGE_VIEW_TYPE_2D).subresource_range(range);

        let mut vk_image_view = VkNonDispatchableHandle::default();
        // SAFETY: le device est valide, et la description ne contient que des données qui vivent jusqu'à la fin de l'appel.
        let result = unsafe { device.vulkan().v1_0().vk_create_image_view(&device.vk_handle, &create_info, &mut vk_image_view) };
        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        Ok(Self { vk_handle, vk_image_view, swap_chain: Arc::clone(swap_chain) })
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle
    }

    pub fn image_view_handle(&self) -> VkNonDispatchableHandle {
        self.vk_image_view
    }
}

impl Drop for RawSwapChainImage {
    fn drop(&mut self) {
        let device = self.swap_chain.device();
        // SAFETY: le handle vient de `new`, et `Drop` ne passe qu'une fois. Le GPU ne doit plus s'en servir : voir `wrappers`.
        unsafe { device.vulkan().v1_0().vk_destroy_image_view(&device.vk_handle, self.vk_image_view) };
    }
}
