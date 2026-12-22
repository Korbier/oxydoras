use std::ffi::c_void;
use crate::binding::vk_vulkan_1_0::vk_constants:: VkInfoStructureType;
use crate::binding::vk_vulkan_1_2::vk_flags::VkDescriptorBindingFlags;

#[repr(C)]
#[derive(Debug)]
pub struct VkDescriptorSetLayoutBindingFlagsCreateInfo {
    pub s_type: VkInfoStructureType,
    pub p_next: *const c_void,
    pub binding_count: u32,
    pub binding_flags: *const VkDescriptorBindingFlags,
}

impl Default for VkDescriptorSetLayoutBindingFlagsCreateInfo {
    fn default() -> Self {
        VkDescriptorSetLayoutBindingFlagsCreateInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_BINDING_FLAGS_CREATE_INFO,
            p_next: std::ptr::null(),
            binding_count: 0,
            binding_flags: std::ptr::null(),
        }
    }
}