use std::sync::Arc;
use crate::binding::vk_vulkan_1_0::vk_constants::{VkFormat, VkImageTiling, VkImageViewType};
use crate::binding::vk_vulkan_1_0::vk_flags::{VkImageAspectFlags, VkImageUsageFlags};
use crate::binding::vk_vulkan_1_0::vk_image_view_create_info::VkImageSubresourceRange;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_types::VkDeviceSize;
use crate::errors::vk_error::VkError;
use crate::toolkit::context::device::Device;
use crate::toolkit::memory::{MemoryAllocation, ResourceKind};
use crate::wrappers::device_memory::RawDeviceMemory;
use crate::wrappers::image::{RawImage, RawImageDescription};
use crate::wrappers::image_view::{RawImageView, RawImageViewDescription};

/// Une image, sa mémoire et, sauf si elle ne sert qu'à des copies, une vue sur tout son contenu.
///
/// La vue garde l'image en vie, et l'image sa portion de mémoire : l'ordre des champs ne compte pas.
#[derive(Debug)]
pub struct Image {
    raw_image: Arc<RawImage>,
    allocation: Arc<MemoryAllocation>,
    raw_image_view: Option<RawImageView>,
}

impl Image {
    pub fn new(device: &Device, image_description: &RawImageDescription) -> Result<Self, VkError> {
        let mut raw_image = RawImage::new(device.raw(), image_description)?;

        let kind = if image_description.tiling == VkImageTiling::VK_IMAGE_TILING_LINEAR {
            ResourceKind::Linear
        } else {
            ResourceKind::Optimal
        };
        let allocation = Arc::new(device.allocate_memory(raw_image.memory_requirements(), raw_image.memory_properties, kind)?);
        raw_image.bind(allocation.raw_device_memory(), allocation.offset())?;
        raw_image.memory_owner = Some(allocation.clone());

        let raw_image = Arc::new(raw_image);
        let raw_image_view = if Image::can_have_view(raw_image.usage) { Some(Image::new_image_view(&raw_image)?) } else { None };

        Ok(Self { raw_image, allocation, raw_image_view })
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

    /// Partagée avec d'autres ressources : cette image n'en occupe qu'une portion, à partir de `memory_offset`.
    pub fn raw_device_memory(&self) -> &RawDeviceMemory {
        self.allocation.raw_device_memory()
    }

    pub fn memory_offset(&self) -> VkDeviceSize {
        self.allocation.offset()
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
