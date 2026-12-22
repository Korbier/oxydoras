use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use std::ffi::{c_void};
use std::ptr;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;

#[repr(C)]
#[derive(Debug)]
pub struct VkDescriptorSetAllocateInfo {
    pub s_type: VkInfoStructureType,
    pub p_next: *const c_void,
    pub descriptor_pool: VkNonDispatchableHandle,
    pub descriptor_set_count: u32,
    pub p_set_layouts: *const VkNonDispatchableHandle,
}

impl Default for VkDescriptorSetAllocateInfo {
    fn default() -> Self {
        VkDescriptorSetAllocateInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_DESCRIPTOR_SET_ALLOCATE_INFO,
            p_next: ptr::null(),
            descriptor_pool: VkNonDispatchableHandle::default(),
            descriptor_set_count: 0,
            p_set_layouts: ptr::null(),
        }
    }
}
