use std::sync::Arc;
use crate::binding::vk_vulkan_1_0::vk_constants::{VkFormat, VkImageViewType};
use crate::binding::vk_vulkan_1_0::vk_flags::{VkImageAspectFlags, VkImageUsageFlags, VkMemoryPropertyFlags};
use crate::binding::vk_vulkan_1_0::vk_image_view_create_info::VkImageSubresourceRange;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::errors::vk_error::VkError;
use crate::toolkit::context::device::Device;
use crate::wrappers::device_memory::{RawDeviceMemory, RawDeviceMemoryDescription};
use crate::wrappers::image::{RawImage, RawImageDescription};
use crate::wrappers::image_view::{RawImageView, RawImageViewDescription};

/// Une image, sa mémoire et, sauf si elle ne sert qu'à des copies, une vue sur tout son contenu.
///
/// La vue garde l'image en vie, et l'image sa mémoire : l'ordre des champs ne compte pas.
#[derive(Debug)]
pub struct Image {
    raw_image: Arc<RawImage>,
    raw_device_memory: Arc<RawDeviceMemory>,
    raw_image_view: Option<RawImageView>,
}

impl Image {
    pub fn new(device: &Device, image_description: &RawImageDescription) -> Result<Self, VkError> {
        let mut raw_image = RawImage::new(device.raw(), image_description)?;
        let raw_device_memory = Image::allocate(device, &mut raw_image)?;

        let raw_image = Arc::new(raw_image);
        let raw_image_view = if Image::can_have_view(raw_image.usage) { Some(Image::new_image_view(&raw_image)?) } else { None };

        Ok(Self { raw_image, raw_device_memory, raw_image_view })
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.raw_image.handle()
    }

    pub fn raw_image(&self) -> &RawImage {
        &self.raw_image
    }

    /// La vue par défaut, sur toutes les couches et tous les niveaux de mipmap. Pour un format qui a une profondeur et un
    /// stencil, elle montre la profondeur : un shader ne peut lire que l'un des deux.
    ///
    /// Renvoie `VkError::ImageNoDefaultView` si l'image ne sert qu'à des copies : Vulkan lui interdit d'avoir une vue.
    pub fn raw_image_view(&self) -> Result<&RawImageView, VkError> {
        self.raw_image_view.as_ref().ok_or(VkError::ImageNoDefaultView)
    }

    pub fn raw_device_memory(&self) -> &RawDeviceMemory {
        &self.raw_device_memory
    }

    /// Une vue de plus, par exemple sur une seule couche. Elle peut survivre à `Image`.
    pub fn create_view(&self, description: &RawImageViewDescription) -> Result<RawImageView, VkError> {
        RawImageView::new(&self.raw_image, description)
    }

    /// Ce que montre la vue par défaut. Dépend du format, pas de l'usage : une image de profondeur peut n'être que lue par
    /// un shader.
    pub fn default_view_aspect(format: VkFormat) -> VkImageAspectFlags {
        if format.has_depth_component() {
            VkImageAspectFlags::VK_IMAGE_ASPECT_DEPTH_BIT
        } else if format.has_stencil_component() {
            VkImageAspectFlags::VK_IMAGE_ASPECT_STENCIL_BIT
        } else {
            VkImageAspectFlags::VK_IMAGE_ASPECT_COLOR_BIT
        }
    }
}

impl Image {
    fn allocate(device: &Device, raw_image: &mut RawImage) -> Result<Arc<RawDeviceMemory>, VkError> {
        // Même choix que pour `Buffer` : le GPU voit les écritures du CPU sans `vkFlushMappedMemoryRanges`.
        let mut memory_properties = raw_image.memory_properties;
        if memory_properties.contains(VkMemoryPropertyFlags::VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT) {
            memory_properties |= VkMemoryPropertyFlags::VK_MEMORY_PROPERTY_HOST_COHERENT_BIT;
        }

        let requirements = &raw_image.memory_requirements;
        let memory_type_index = device.physical_device().find_memory_type(requirements.memory_type_bits, memory_properties)?;
        let raw_device_memory = Arc::new(RawDeviceMemory::new(device.raw(), &RawDeviceMemoryDescription { size: requirements.size, memory_type_index })?);

        raw_image.bind(&raw_device_memory)?;

        Ok(raw_device_memory)
    }

    /// Les usages pour lesquels Vulkan accepte une vue. Les copies n'en ont pas besoin.
    fn can_have_view(usage: VkImageUsageFlags) -> bool {
        usage.intersects(
            VkImageUsageFlags::VK_IMAGE_USAGE_SAMPLED_BIT
                | VkImageUsageFlags::VK_IMAGE_USAGE_STORAGE_BIT
                | VkImageUsageFlags::VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT
                | VkImageUsageFlags::VK_IMAGE_USAGE_DEPTH_STENCIL_ATTACHMENT_BIT
                | VkImageUsageFlags::VK_IMAGE_USAGE_TRANSIENT_ATTACHMENT_BIT
                | VkImageUsageFlags::VK_IMAGE_USAGE_INPUT_ATTACHMENT_BIT,
        )
    }

    fn new_image_view(raw_image: &Arc<RawImage>) -> Result<RawImageView, VkError> {
        let description = RawImageViewDescription {
            view_type: if raw_image.layers > 1 {
                VkImageViewType::VK_IMAGE_VIEW_TYPE_2D_ARRAY
            } else {
                VkImageViewType::VK_IMAGE_VIEW_TYPE_2D
            },
            image_subresource_range: VkImageSubresourceRange {
                aspect_mask: Image::default_view_aspect(raw_image.format),
                layer_count: raw_image.layers,
                level_count: raw_image.mip_levels,
                ..Default::default()
            },
        };
        RawImageView::new(raw_image, &description)
    }
}
