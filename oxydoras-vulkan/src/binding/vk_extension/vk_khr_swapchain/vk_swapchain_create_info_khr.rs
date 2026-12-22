use crate::binding::vk_extension::vk_khr_display::vk_flags::VkSurfaceTransformFlagsKHR;
use crate::binding::vk_extension::vk_khr_surface::vk_flags::VkCompositeAlphaFlagsKHR;
use crate::binding::vk_extension::vk_khr_surface::vk_types::{VkColorSpaceKHR, VkPresentModeKHR};
use crate::binding::vk_extension::vk_khr_swapchain::vk_flags::VkSwapchainCreateFlagsKHR;
use crate::binding::vk_extension::vk_khr_swapchain::vk_types::VkSharingMode;
use crate::binding::vk_vulkan_1_0::vk_constants::{VkFormat, VkInfoStructureType};
use crate::binding::vk_vulkan_1_0::vk_flags::VkImageUsageFlags;
use crate::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_types::{VkBool32, VkExtent2D};
use std::ffi::c_void;
use std::ptr;

#[repr(C)]
#[derive(Debug)]
pub struct VkSwapchainCreateInfoKHR {
    pub s_type: VkInfoStructureType,
    pub p_next: *const c_void,
    pub flags: VkSwapchainCreateFlagsKHR,
    pub surface: VkNonDispatchableHandle,
    pub min_image_count: u32,
    pub image_format: VkFormat,
    pub image_color_space: VkColorSpaceKHR,
    pub image_extent: VkExtent2D,
    pub image_array_layers: u32,
    pub image_usage: VkImageUsageFlags,
    pub image_sharing_mode: VkSharingMode,
    pub queue_family_index_count: u32,
    pub p_queue_family_indices: *const u32,
    pub pre_transform: VkSurfaceTransformFlagsKHR,
    pub composite_alpha: VkCompositeAlphaFlagsKHR,
    pub present_mode: VkPresentModeKHR,
    pub clipped: VkBool32,
    pub old_swapchain: VkHandle,
}

impl Default for VkSwapchainCreateInfoKHR {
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
            image_sharing_mode: VkSharingMode::VK_SHARING_MODE_CONCURRENT,
            queue_family_index_count: 0,
            p_queue_family_indices: ptr::null(),
            pre_transform: VkSurfaceTransformFlagsKHR::empty(),
            composite_alpha: VkCompositeAlphaFlagsKHR::empty(),
            present_mode: VkPresentModeKHR::VK_PRESENT_MODE_IMMEDIATE_KHR,
            clipped: VkBool32::VK_FALSE,
            old_swapchain: VkHandle::default(),
        }
    }
}
