use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;

impl VkInfoStructureType {
    pub const VK_STRUCTURE_TYPE_WIN32_SURFACE_CREATE_INFO_KHR: Self = Self(1_000_009_000);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
#[repr(transparent)]
pub struct VkPresentModeKHR(pub i32);
impl VkPresentModeKHR {
    pub const VK_PRESENT_MODE_IMMEDIATE_KHR: VkPresentModeKHR = VkPresentModeKHR(0);
    pub const VK_PRESENT_MODE_MAILBOX_KHR: VkPresentModeKHR = VkPresentModeKHR(1);
    pub const VK_PRESENT_MODE_FIFO_KHR: VkPresentModeKHR = VkPresentModeKHR(2);
    pub const VK_PRESENT_MODE_FIFO_RELAXED_KHR: VkPresentModeKHR = VkPresentModeKHR(3);
    pub const VK_PRESENT_MODE_SHARED_DEMAND_REFRESH_KHR: VkPresentModeKHR = VkPresentModeKHR(1000111000);
    pub const VK_PRESENT_MODE_SHARED_CONTINUOUS_REFRESH_KHR: VkPresentModeKHR = VkPresentModeKHR(1000111001);
    pub const VK_PRESENT_MODE_FIFO_LATEST_READY_KHR: VkPresentModeKHR = VkPresentModeKHR(1000361000);
    pub const VK_PRESENT_MODE_FIFO_LATEST_READY_EXT: VkPresentModeKHR = VkPresentModeKHR::VK_PRESENT_MODE_FIFO_LATEST_READY_KHR;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
#[repr(transparent)]
pub struct VkColorSpaceKHR(pub i32);
impl VkColorSpaceKHR {
    pub const VK_COLOR_SPACE_SRGB_NONLINEAR_KHR: VkColorSpaceKHR = VkColorSpaceKHR(0);
    pub const VK_COLOR_SPACE_DISPLAY_P3_NONLINEAR_EXT: VkColorSpaceKHR = VkColorSpaceKHR(1000104001);
    pub const VK_COLOR_SPACE_EXTENDED_SRGB_LINEAR_EXT: VkColorSpaceKHR = VkColorSpaceKHR(1000104002);
    pub const VK_COLOR_SPACE_DISPLAY_P3_LINEAR_EXT: VkColorSpaceKHR = VkColorSpaceKHR(1000104003);
    pub const VK_COLOR_SPACE_DCI_P3_NONLINEAR_EXT: VkColorSpaceKHR = VkColorSpaceKHR(1000104004);
    pub const VK_COLOR_SPACE_BT709_LINEAR_EXT: VkColorSpaceKHR = VkColorSpaceKHR(1000104005);
    pub const VK_COLOR_SPACE_BT709_NONLINEAR_EXT: VkColorSpaceKHR = VkColorSpaceKHR(1000104006);
    pub const VK_COLOR_SPACE_BT2020_LINEAR_EXT: VkColorSpaceKHR = VkColorSpaceKHR(1000104007);
    pub const VK_COLOR_SPACE_HDR10_ST2084_EXT: VkColorSpaceKHR = VkColorSpaceKHR(1000104008);
    pub const VK_COLOR_SPACE_DOLBYVISION_EXT: VkColorSpaceKHR = VkColorSpaceKHR(1000104009);
    pub const VK_COLOR_SPACE_HDR10_HLG_EXT: VkColorSpaceKHR = VkColorSpaceKHR(1000104010);
    pub const VK_COLOR_SPACE_ADOBERGB_LINEAR_EXT: VkColorSpaceKHR = VkColorSpaceKHR(1000104011);
    pub const VK_COLOR_SPACE_ADOBERGB_NONLINEAR_EXT: VkColorSpaceKHR = VkColorSpaceKHR(1000104012);
    pub const VK_COLOR_SPACE_PASS_THROUGH_EXT: VkColorSpaceKHR = VkColorSpaceKHR(1000104013);
    pub const VK_COLOR_SPACE_EXTENDED_SRGB_NONLINEAR_EXT: VkColorSpaceKHR = VkColorSpaceKHR(1000104014);
    pub const VK_COLOR_SPACE_DISPLAY_NATIVE_AMD: VkColorSpaceKHR = VkColorSpaceKHR(1000213000);
    pub const VK_COLORSPACE_SRGB_NONLINEAR_KHR: VkColorSpaceKHR = VkColorSpaceKHR::VK_COLOR_SPACE_SRGB_NONLINEAR_KHR;
    pub const VK_COLOR_SPACE_DCI_P3_LINEAR_EXT: VkColorSpaceKHR = VkColorSpaceKHR::VK_COLOR_SPACE_DISPLAY_P3_LINEAR_EXT;
}
