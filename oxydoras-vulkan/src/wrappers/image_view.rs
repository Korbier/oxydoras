use crate::binding::vk_vulkan::VkVulkan;
use crate::binding::vk_vulkan_1_0::vk_image_view_create_info::{VkImageSubresourceRange, VkImageViewCreateInfo};
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::wrappers::device::RawDevice;
use crate::wrappers::image::RawImage;
use crate::binding::vk_vulkan_1_0::vk_constants::{VkImageViewType, VkResult};
use crate::binding::vk_vulkan_1_0::vk_flags::{VkImageAspectFlags, VkImageUsageFlags};
use crate::errors::vk_error::VkError;

#[derive(Debug, Clone, Copy)]
pub struct RawImageViewDescription {
    pub view_type: VkImageViewType,
    pub image_subresource_range: VkImageSubresourceRange,
}

#[derive(Debug, Default)]
pub struct RawImageView {
    pub(crate) vk_handle: VkNonDispatchableHandle,
    device: Arc<RawDevice>,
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
impl RawImageView {

    pub fn new(vk_device: &RawDevice, vk_image: &RawImage, description: &RawImageViewDescription) -> Result<Self, VkError> {
       
        let create_info = VkImageViewCreateInfo::default()
            .image(vk_image.vk_handle)
            .format(vk_image.format)
            .view_type(description.view_type)
            .subresource_range(description.image_subresource_range);

        let mut vk_handle = VkNonDispatchableHandle::default();
        let result = vk_vulkan.v1_0().vk_create_image_view(&vk_device.vk_handle, &create_info, &mut vk_handle);

        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        Ok({
            image_view,
            device: Arc::clone(vk_device),
        })

    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle
    }

}

impl Drop for RawImageView {
    fn drop(&mut self) {
        self.device.vulkan().v1_0().vk_destroy_image_view(&self.device.vk_handle, self.vk_handle);
    }
}