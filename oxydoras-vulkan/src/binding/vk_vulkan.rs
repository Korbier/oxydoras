use crate::binding::vk_library::VkLibrary;
use crate::binding::vk_load_error::VkLoadError;
use crate::binding::{vk_vulkan_1_0, vk_vulkan_1_1, vk_vulkan_1_2, vk_vulkan_1_3, vk_vulkan_1_4};

#[derive(Debug)]
pub struct VkVulkan {
    pub vk_vulkan_1_0: vk_vulkan_1_0::vk_vulkan::VkVulkan,
    pub vk_vulkan_1_1: vk_vulkan_1_1::vk_vulkan::VkVulkan,
    pub vk_vulkan_1_2: vk_vulkan_1_2::vk_vulkan::VkVulkan,
    pub vk_vulkan_1_3: vk_vulkan_1_3::vk_vulkan::VkVulkan,
    pub vk_vulkan_1_4: vk_vulkan_1_4::vk_vulkan::VkVulkan,
    _library: VkLibrary,
}

impl VkVulkan {
    pub fn new(vk_library: VkLibrary) -> Result<Self, VkLoadError> {
        Ok(Self {
            vk_vulkan_1_0: vk_vulkan_1_0::vk_vulkan::VkVulkan::new(&vk_library)?,
            vk_vulkan_1_1: vk_vulkan_1_1::vk_vulkan::VkVulkan::new(&vk_library)?,
            vk_vulkan_1_2: vk_vulkan_1_2::vk_vulkan::VkVulkan::new(&vk_library)?,
            vk_vulkan_1_3: vk_vulkan_1_3::vk_vulkan::VkVulkan::new(&vk_library)?,
            vk_vulkan_1_4: vk_vulkan_1_4::vk_vulkan::VkVulkan::new(&vk_library)?,
            _library: vk_library,
        })
    }
}
