use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;

impl VkInfoStructureType {
    pub const VK_STRUCTURE_TYPE_SWAPCHAIN_CREATE_INFO_KHR: Self = Self(1_000_001_000);
    pub const VK_STRUCTURE_TYPE_PRESENT_INFO_KHR : Self = Self(1_000_001_001);
}

#[derive(Debug, Copy, Clone)]
pub struct VkSharingMode(pub i32);

impl VkSharingMode {
    pub const VK_SHARING_MODE_EXCLUSIVE: Self = Self(0);
    pub const VK_SHARING_MODE_CONCURRENT: Self = Self(1);
}
