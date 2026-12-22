use crate::binding::vk_extension::vk_khr_surface::vk_types::VkColorSpaceKHR;
use crate::binding::vk_vulkan_1_0::vk_constants::VkFormat;
use std::fmt::{Display, Formatter};

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct VkSurfaceFormatKHR {
    pub format: VkFormat,
    pub color_space: VkColorSpaceKHR,
}

impl Display for VkSurfaceFormatKHR {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}/{:?}", self.format, self.color_space)
    }
}
