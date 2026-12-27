use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;

impl VkInfoStructureType {
    pub const VK_STRUCTURE_TYPE_SWAPCHAIN_CREATE_INFO_KHR: Self = Self(1_000_001_000);
    pub const VK_STRUCTURE_TYPE_PRESENT_INFO_KHR: Self = Self(1_000_001_001);
}
