use bitflags::bitflags;
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct VkCompositeAlphaFlagsKHR(u32);

bitflags! {
    impl VkCompositeAlphaFlagsKHR: u32 {
        const VK_COMPOSITE_ALPHA_OPAQUE_BIT_KHR = 0x00000001;
        const VK_COMPOSITE_ALPHA_PRE_MULTIPLIED_BIT_KHR = 0x00000002;
        const VK_COMPOSITE_ALPHA_POST_MULTIPLIED_BIT_KHR = 0x00000004;
        const VK_COMPOSITE_ALPHA_INHERIT_BIT_KHR = 0x00000008;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VkWin32SurfaceCreateFlagsKHR: u32 {
        const RESERVED = 0x00000000;
    }
}
