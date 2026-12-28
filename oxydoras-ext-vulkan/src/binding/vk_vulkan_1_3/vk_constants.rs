use crate::binding::vk_vulkan_1_0::vk_constants::{VkDynamicState, VkInfoStructureType};

impl VkInfoStructureType {
    pub const VK_STRUCTURE_TYPE_RENDERING_INFO: Self = Self(1000044000);
    pub const VK_STRUCTURE_TYPE_RENDERING_ATTACHMENT_INFO: Self = Self(1000044001);
    pub const VK_STRUCTURE_TYPE_PIPELINE_RENDERING_CREATE_INFO: Self = Self(1000044002);
    pub const VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DYNAMIC_RENDERING_FEATURES: Self = Self(1000044003);
    pub const VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SYNCHRONIZATION_2_FEATURES: Self = Self(1000314007);
}

impl VkDynamicState {
    pub const VK_DYNAMIC_STATE_CULL_MODE: Self = Self(1000267000);
    pub const VK_DYNAMIC_STATE_FRONT_FACE: Self = Self(1000267001);
}
