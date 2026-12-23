use crate::binding::vk_vulkan::VkVulkan;
use crate::binding::vk_vulkan_1_0::vk_image_view_create_info::{VkImageSubresourceRange, VkImageViewCreateInfo,};
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::wrappers::device::Device;
use crate::wrappers::image::Image;
use crate::binding::vk_vulkan_1_0::vk_constants::{VkImageViewType, VkResult};
use crate::binding::vk_vulkan_1_0::vk_flags::{VkImageAspectFlags, VkImageUsageFlags};
use crate::errors::vk_error::VkError;

#[derive(Debug, Clone, Copy)]
pub struct ImageViewDescription {
    pub view_type: VkImageViewType,
    pub image_subresource_range: VkImageSubresourceRange,
}

#[derive(Debug, Default)]
pub struct ImageView {
    pub(crate) vk_handle: VkNonDispatchableHandle,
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
impl ImageView {

    pub fn from_image(vk_vulkan: &VkVulkan, vk_device: &Device, vk_image: &Image) -> Result<Self, VkError> {
        let description = ImageViewDescription {
            view_type: if vk_image.layers > 1 {
                VkImageViewType::VK_IMAGE_VIEW_TYPE_2D_ARRAY
            } else {
                VkImageViewType::VK_IMAGE_VIEW_TYPE_2D
            },
            image_subresource_range: VkImageSubresourceRange {
                aspect_mask: if vk_image.usage.contains(VkImageUsageFlags::VK_IMAGE_USAGE_DEPTH_STENCIL_ATTACHMENT_BIT) {
                    VkImageAspectFlags::VK_IMAGE_ASPECT_DEPTH_BIT
                } else {
                    VkImageAspectFlags::VK_IMAGE_ASPECT_COLOR_BIT
                },
                layer_count: vk_image.layers,
                level_count: vk_image.mip_levels,
                ..Default::default()
            },
        };
        Self::new(vk_vulkan, vk_device, vk_image, &description)
    }

    pub fn new(vk_vulkan: &VkVulkan, vk_device: &Device, vk_image: &Image, description: &ImageViewDescription) -> Result<Self, VkError> {

        let mut image_view = ImageView::default();

        let create_info = VkImageViewCreateInfo {
            image: vk_image.vk_handle.get().raw_ptr(),
            format: vk_image.format,
            view_type: description.view_type,
            subresource_range: description.image_subresource_range,
            ..Default::default()
        };

        let result = vk_vulkan.vk_vulkan_1_0.vk_create_image_view(&vk_device.vk_handle, &create_info, &mut image_view.vk_handle);

        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        Ok(image_view)

    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle
    }

    pub fn destroy(&self, vk_vulkan: &VkVulkan, vk_device: &Device) {
        vk_vulkan.vk_vulkan_1_0.vk_destroy_image_view(&vk_device.vk_handle, self.vk_handle);
    }

}
