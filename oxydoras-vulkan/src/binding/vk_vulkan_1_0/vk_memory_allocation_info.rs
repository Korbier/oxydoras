use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use std::ffi::{c_void};
use std::ptr;
use crate::binding::vk_vulkan_1_0::vk_types::VkDeviceSize;

#[repr(C)]
#[derive(Debug)]
pub struct VkMemoryAllocateInfo {
    pub s_type: VkInfoStructureType,
    pub p_next: *const c_void,
    pub allocation_size: VkDeviceSize,
    pub memory_type_index: u32,
}

impl Default for VkMemoryAllocateInfo {
    fn default() -> Self {
        VkMemoryAllocateInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO,
            p_next: ptr::null(),
            allocation_size: VkDeviceSize::default(),
            memory_type_index: 0,
        }
    }
}
