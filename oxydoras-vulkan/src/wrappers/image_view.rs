use std::sync::Arc;
use crate::binding::vk_vulkan_1_0::vk_image_view_create_info::{VkImageSubresourceRange, VkImageViewCreateInfo};
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::wrappers::image::RawImage;
use crate::binding::vk_vulkan_1_0::vk_constants::{VkImageViewType, VkResult};
use crate::errors::vk_error::VkError;

#[derive(Debug, Clone, Copy)]
pub struct RawImageViewDescription {
    pub view_type: VkImageViewType,
    pub image_subresource_range: VkImageSubresourceRange,
}

#[derive(Debug)]
pub struct RawImageView {
    pub(crate) vk_handle: VkNonDispatchableHandle,

    /// Garde en vie l'image, et avec elle sa mémoire et le device.
    image: Arc<RawImage>,
}

/// Wrapper pattern
///
/// new(...)
///     Creates the Vulkan object.
///
/// handle()
///     Returns the underlying Vulkan handle.
impl RawImageView {
    pub fn new(image: &Arc<RawImage>, description: &RawImageViewDescription) -> Result<Self, VkError> {
        let create_info = VkImageViewCreateInfo::default().image(image.vk_handle).format(image.format).view_type(description.view_type).subresource_range(description.image_subresource_range);

        let mut vk_handle = VkNonDispatchableHandle::default();
        // SAFETY: le device est valide, et la description ne contient que des données qui vivent jusqu'à la fin de l'appel.
        let result = unsafe { image.device.vulkan().v1_0().vk_create_image_view(&image.device.vk_handle, &create_info, &mut vk_handle) };

        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        Ok(Self { vk_handle, image: Arc::clone(image) })
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle
    }
}

impl Drop for RawImageView {
    fn drop(&mut self) {
        // SAFETY: le handle vient de `new`, et `Drop` ne passe qu'une fois. Le GPU ne doit plus s'en servir : voir `wrappers`.
        unsafe { self.image.device.vulkan().v1_0().vk_destroy_image_view(&self.image.device.vk_handle, self.vk_handle) };
    }
}
