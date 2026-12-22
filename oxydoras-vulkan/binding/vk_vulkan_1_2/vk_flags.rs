use bitflags::bitflags;

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkResolveModeFlags: u32 {
        const VK_RESOLVE_MODE_NONE = 0;
        const VK_RESOLVE_MODE_SAMPLE_ZERO_BIT = 0x00000001;
        const VK_RESOLVE_MODE_AVERAGE_BIT = 0x00000002;
        const VK_RESOLVE_MODE_MIN_BIT = 0x00000004;
        const VK_RESOLVE_MODE_MAX_BIT = 0x00000008;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkDescriptorBindingFlags : u32 {
        const VK_DESCRIPTOR_BINDING_UPDATE_AFTER_BIND_BIT = 0x00000001;
        const VK_DESCRIPTOR_BINDING_UPDATE_UNUSED_WHILE_PENDING_BIT = 0x00000002;
        const VK_DESCRIPTOR_BINDING_PARTIALLY_BOUND_BIT = 0x00000004;
        const VK_DESCRIPTOR_BINDING_VARIABLE_DESCRIPTOR_COUNT_BIT = 0x00000008;
        const VK_DESCRIPTOR_BINDING_UPDATE_AFTER_BIND_BIT_EXT = 0x00000001;
        const VK_DESCRIPTOR_BINDING_UPDATE_UNUSED_WHILE_PENDING_BIT_EXT = 0x00000002;
        const VK_DESCRIPTOR_BINDING_PARTIALLY_BOUND_BIT_EXT = 0x00000004;
        const VK_DESCRIPTOR_BINDING_VARIABLE_DESCRIPTOR_COUNT_BIT_EXT = 0x00000008;
    }
}

