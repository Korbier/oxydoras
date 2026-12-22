use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;

impl VkInfoStructureType {
    pub const VK_STRUCTURE_TYPE_DEBUG_UTILS_OBJECT_NAME_INFO_EXT : Self = Self(1_000_128_000);
    pub const VK_STRUCTURE_TYPE_DEBUG_UTILS_OBJECT_TAG_INFO_EXT : Self = Self(1_000_128_001);
    pub const VK_STRUCTURE_TYPE_DEBUG_UTILS_LABEL_EXT : Self = Self(1_000_128_002);
    pub const VK_STRUCTURE_TYPE_DEBUG_UTILS_MESSENGER_CALLBACK_DATA_EXT : Self = Self(1_000_128_003);
    pub const VK_STRUCTURE_TYPE_DEBUG_UTILS_MESSENGER_CREATE_INFO_EXT : Self = Self(1_000_128_004);
}
