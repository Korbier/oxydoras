use crate::binding::vk_chain::{VkExtends, chain_next};
use crate::binding::vk_extension::vk_khr_display::vk_flags::VkSurfaceTransformFlagsKHR;
use crate::binding::vk_extension::vk_khr_surface::vk_flags::VkCompositeAlphaFlagsKHR;
use crate::binding::vk_extension::vk_khr_surface::vk_types::{VkColorSpaceKHR, VkPresentModeKHR};
use crate::binding::vk_extension::vk_khr_swapchain::vk_flags::VkSwapchainCreateFlagsKHR;
use crate::binding::vk_extension::vk_khr_swapchain::vk_types::VkSharingMode;
use crate::binding::vk_vulkan_1_0::vk_constants::{VkFormat, VkInfoStructureType};
use crate::binding::vk_vulkan_1_0::vk_flags::VkImageUsageFlags;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_types::{VkBool32, VkExtent2D};
use std::ffi::c_void;
use std::marker::PhantomData;
use std::ptr;

/// Réglages d'un swapchain.
///
/// `surface`, `min_image_count`, `image_format`, `image_color_space`, `image_extent` et `image_usage` sont à remplir : ils dépendent de la
/// fenêtre et du GPU. Les autres ont une valeur par défaut :
///
/// - `image_sharing_mode` : `EXCLUSIVE`, une seule famille de queues utilise les images ;
/// - `present_mode` : `FIFO`, au rythme de l'écran, le seul mode garanti partout ;
/// - `pre_transform` : `IDENTITY`, à remplacer par `current_transform` de la surface si l'écran peut être tourné ;
/// - `composite_alpha` : `OPAQUE`, la fenêtre n'est pas transparente.
#[repr(C)]
#[derive(Debug)]
pub struct VkSwapchainCreateInfoKHR<'a> {
    pub s_type: VkInfoStructureType,
    p_next: *const c_void,
    pub flags: VkSwapchainCreateFlagsKHR,
    pub surface: VkNonDispatchableHandle,
    pub min_image_count: u32,
    pub image_format: VkFormat,
    pub image_color_space: VkColorSpaceKHR,
    pub image_extent: VkExtent2D,
    pub image_array_layers: u32,
    pub image_usage: VkImageUsageFlags,
    pub image_sharing_mode: VkSharingMode,
    queue_family_index_count: u32,
    p_queue_family_indices: *const u32,
    pub pre_transform: VkSurfaceTransformFlagsKHR,
    pub composite_alpha: VkCompositeAlphaFlagsKHR,
    pub present_mode: VkPresentModeKHR,
    pub clipped: VkBool32,
    pub old_swapchain: VkNonDispatchableHandle,
    _marker: PhantomData<&'a ()>,
}

impl<'a> VkSwapchainCreateInfoKHR<'a> {
    pub fn surface(mut self, surface: VkNonDispatchableHandle) -> Self {
        self.surface = surface;
        self
    }

    pub fn min_image_count(mut self, min_image_count: u32) -> Self {
        self.min_image_count = min_image_count;
        self
    }

    pub fn image_format(mut self, image_format: VkFormat) -> Self {
        self.image_format = image_format;
        self
    }

    pub fn image_color_space(mut self, image_color_space: VkColorSpaceKHR) -> Self {
        self.image_color_space = image_color_space;
        self
    }

    pub fn image_extent(mut self, image_extent: VkExtent2D) -> Self {
        self.image_extent = image_extent;
        self
    }

    pub fn image_usage(mut self, image_usage: VkImageUsageFlags) -> Self {
        self.image_usage = image_usage;
        self
    }

    pub fn image_sharing_mode(mut self, image_sharing_mode: VkSharingMode) -> Self {
        self.image_sharing_mode = image_sharing_mode;
        self
    }

    /// Familles de queues qui se partagent les images, avec `VK_SHARING_MODE_CONCURRENT` seulement.
    pub fn queue_family_indices(mut self, queue_family_indices: &'a [u32]) -> Self {
        self.queue_family_index_count = queue_family_indices.len() as _;
        self.p_queue_family_indices = queue_family_indices.as_ptr();
        self
    }

    pub fn pre_transform(mut self, pre_transform: VkSurfaceTransformFlagsKHR) -> Self {
        self.pre_transform = pre_transform;
        self
    }

    pub fn composite_alpha(mut self, composite_alpha: VkCompositeAlphaFlagsKHR) -> Self {
        self.composite_alpha = composite_alpha;
        self
    }

    pub fn present_mode(mut self, present_mode: VkPresentModeKHR) -> Self {
        self.present_mode = present_mode;
        self
    }

    pub fn clipped(mut self, clipped: VkBool32) -> Self {
        self.clipped = clipped;
        self
    }

    /// Swapchain à remplacer, par exemple quand la fenêtre change de taille. Il reste à détruire ensuite.
    pub fn old_swapchain(mut self, old_swapchain: VkNonDispatchableHandle) -> Self {
        self.old_swapchain = old_swapchain;
        self
    }

    /// Ajoute une extension à la chaîne `p_next`.
    pub fn push_next<T: VkExtends<Self>>(mut self, next: &'a mut T) -> Self {
        self.p_next = chain_next::<Self, T>(self.p_next, next);
        self
    }
}

impl Default for VkSwapchainCreateInfoKHR<'_> {
    fn default() -> Self {
        VkSwapchainCreateInfoKHR {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_SWAPCHAIN_CREATE_INFO_KHR,
            p_next: ptr::null(),
            flags: VkSwapchainCreateFlagsKHR::empty(),
            surface: VkNonDispatchableHandle::default(),
            min_image_count: 0,
            image_format: VkFormat::VK_FORMAT_UNDEFINED,
            image_color_space: VkColorSpaceKHR::VK_COLOR_SPACE_SRGB_NONLINEAR_KHR,
            image_extent: VkExtent2D::new(0, 0),
            image_array_layers: 1,
            image_usage: VkImageUsageFlags::empty(),
            image_sharing_mode: VkSharingMode::VK_SHARING_MODE_EXCLUSIVE,
            queue_family_index_count: 0,
            p_queue_family_indices: ptr::null(),
            pre_transform: VkSurfaceTransformFlagsKHR::VK_SURFACE_TRANSFORM_IDENTITY_BIT_KHR,
            composite_alpha: VkCompositeAlphaFlagsKHR::VK_COMPOSITE_ALPHA_OPAQUE_BIT_KHR,
            present_mode: VkPresentModeKHR::VK_PRESENT_MODE_FIFO_KHR,
            clipped: VkBool32::VK_FALSE,
            old_swapchain: VkNonDispatchableHandle::default(),
            _marker: PhantomData,
        }
    }
}
