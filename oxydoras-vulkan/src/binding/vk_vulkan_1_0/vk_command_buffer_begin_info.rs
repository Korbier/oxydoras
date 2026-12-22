use std::ffi::c_void;
use crate::binding::vk_vulkan_1_0::vk_command_buffer_inheritance_info::VkCommandBufferInheritanceInfo;
use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_flags::VkCommandBufferUsageFlags;

#[repr(C)]
#[derive(Debug)]
pub struct VkCommandBufferBeginInfo {
    pub s_type: VkInfoStructureType,
    pub p_next: *const c_void,
    pub flags: VkCommandBufferUsageFlags,
    pub p_inheritance_info: *const VkCommandBufferInheritanceInfo,
}

impl VkCommandBufferBeginInfo {
    pub fn new(flags: VkCommandBufferUsageFlags) -> Self {
        VkCommandBufferBeginInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO,
            p_next: std::ptr::null(),
            flags,
            p_inheritance_info: std::ptr::null(),
        }
    }
}

impl Default for VkCommandBufferBeginInfo {
    fn default() -> Self {
        VkCommandBufferBeginInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO,
            p_next: std::ptr::null(),
            flags: VkCommandBufferUsageFlags::default(),
            p_inheritance_info: std::ptr::null(),
        }
    }
}
