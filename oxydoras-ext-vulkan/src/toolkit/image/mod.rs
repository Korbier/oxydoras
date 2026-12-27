pub mod image_resource;
pub mod sampler;

use std::sync::Arc;
use crate::binding::vk_vulkan_1_0::vk_constants::{VkFormat, VkImageViewType};
use crate::binding::vk_vulkan_1_0::vk_flags::{VkImageAspectFlags, VkImageUsageFlags};
use crate::binding::vk_vulkan_1_0::vk_image_view_create_info::VkImageSubresourceRange;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_types::VkExtent3D;
use crate::errors::vk_error::VkError;
use crate::toolkit::context::device::Device;
use crate::toolkit::image::image_resource::{ImageResource, TrackedLayout};
use crate::wrappers::{MemoryAccess, RawAllocation, RawImage};

pub use crate::wrappers::{RawImageDescription as ImageDescription, RawImageView as ImageView, RawImageViewDescription as ImageViewDescription};

/// Une image, sa mémoire et, sauf si elle ne sert qu'à des copies, une vue sur tout son contenu.
///
/// La vue garde l'image en vie, et l'image sa portion de mémoire : l'ordre des champs ne compte pas.
#[derive(Debug)]
pub struct Image {
    raw_image: Arc<RawImage>,
    raw_allocation: Arc<RawAllocation>,
    image_view: Option<ImageView>,

    tracked_layout: TrackedLayout,
}

impl Image {
    pub fn new(device: &Device, image_description: &ImageDescription, memory_access: MemoryAccess) -> Result<Self, VkError> {
        let (raw_image, raw_allocation) = RawImage::with_allocator(device.raw_allocator(), image_description, memory_access)?;

        let raw_image = Arc::new(raw_image);
        let image_view = if Image::can_have_view(raw_image.usage()) { Some(Image::new_image_view(&raw_image)?) } else { None };

        Ok(Self { raw_image, raw_allocation, image_view, tracked_layout: TrackedLayout::undefined() })
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.raw_image.handle()
    }

    pub fn raw(&self) -> &RawImage {
        &self.raw_image
    }

    /// La taille du premier niveau de mipmap.
    pub fn extent(&self) -> VkExtent3D {
        self.raw_image.extent()
    }

    /// La vue par défaut, sur toutes les couches et tous les niveaux de mipmap. Pour un format qui a une profondeur et un
    /// stencil, elle montre la profondeur : un shader ne peut lire que l'un des deux.
    ///
    /// Renvoie `VkError::ImageNoDefaultView` si l'image ne sert qu'à des copies : Vulkan lui interdit d'avoir une vue.
    pub fn image_view(&self) -> Result<&ImageView, VkError> {
        self.image_view.as_ref().ok_or(VkError::ImageNoDefaultView)
    }

    /// La portion de mémoire que cette image occupe.
    pub fn raw_allocation(&self) -> &RawAllocation {
        &self.raw_allocation
    }

    /// Une vue de plus, par exemple sur une seule couche. Elle peut survivre à `Image`.
    pub fn create_view(&self, description: &ImageViewDescription) -> Result<ImageView, VkError> {
        ImageView::new(&self.raw_image, description)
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

impl ImageResource for Image {
    fn handle(&self) -> VkNonDispatchableHandle {
        self.raw_image.handle()
    }

    fn format(&self) -> VkFormat {
        self.raw_image.format()
    }

    fn layers(&self) -> u32 {
        self.raw_image.layers()
    }

    fn mip_levels(&self) -> u32 {
        self.raw_image.mip_levels()
    }

    fn tracked_layout(&self) -> &TrackedLayout {
        &self.tracked_layout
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

    fn new_image_view(raw_image: &Arc<RawImage>) -> Result<ImageView, VkError> {
        let description = ImageViewDescription {
            view_type: if raw_image.layers() > 1 {
                VkImageViewType::VK_IMAGE_VIEW_TYPE_2D_ARRAY
            } else {
                VkImageViewType::VK_IMAGE_VIEW_TYPE_2D
            },
            image_subresource_range: VkImageSubresourceRange {
                aspect_mask: Image::default_view_aspect(raw_image.format()),
                layer_count: raw_image.layers(),
                level_count: raw_image.mip_levels(),
                ..Default::default()
            },
        };
        ImageView::new(raw_image, &description)
    }
}
