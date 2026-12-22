use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_flags::{VkDescriptorPoolCreateFlags};
use std::ffi::{c_void};
use std::ptr;
use crate::binding::vk_vulkan_1_0::vk_types::{VkDescriptorPoolSize};

#[repr(C)]
#[derive(Debug)]
pub struct VkDescriptorPoolCreateInfo {
    pub s_type: VkInfoStructureType,
    pub p_next: *const c_void,
    pub flags: VkDescriptorPoolCreateFlags,
    pub max_sets: u32,
    pub pool_size_count: u32,
    pub p_pool_sizes: *const VkDescriptorPoolSize,
}

impl Default for VkDescriptorPoolCreateInfo {
    fn default() -> Self {
        VkDescriptorPoolCreateInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_DESCRIPTOR_POOL_CREATE_INFO,
            p_next: ptr::null(),
            flags: VkDescriptorPoolCreateFlags::default(),
            max_sets: 0,
            pool_size_count: 0,
            p_pool_sizes: ptr::null(),
        }
    }
}
