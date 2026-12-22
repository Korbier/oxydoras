use crate::binding::vk_vulkan_1_0::vk_constants::{VkDescriptorType, VkInfoStructureType};
use std::ffi::{c_void};
use std::ptr;
use crate::binding::vk_vulkan_1_0::vk_descriptor_buffer_info::VkDescriptorBufferInfo;
use crate::binding::vk_vulkan_1_0::vk_descriptor_image_info::VkDescriptorImageInfo;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;

#[repr(C)]
#[derive(Debug)]
pub struct VkWriteDescriptorSet {
    pub s_type: VkInfoStructureType,
    pub p_next: *const c_void,
    pub dst_set: VkNonDispatchableHandle,
    pub dst_binding: u32,
    pub dst_array_element: u32,
    pub descriptor_count: u32,
    pub descriptor_type: VkDescriptorType,
    pub p_image_info: *const VkDescriptorImageInfo,
    pub p_buffer_info: *const VkDescriptorBufferInfo,
    pub p_texel_buffer_view: *const VkNonDispatchableHandle,
}

impl Default for VkWriteDescriptorSet {
    fn default() -> Self {
        VkWriteDescriptorSet {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET,
            p_next: ptr::null(),
            dst_set: VkNonDispatchableHandle::null(),
            dst_binding: 0,
            dst_array_element: 0,
            descriptor_count: 0,
            descriptor_type: VkDescriptorType::VK_DESCRIPTOR_TYPE_SAMPLER,
            p_image_info: ptr::null(),
            p_buffer_info: ptr::null(),
            p_texel_buffer_view: ptr::null(),

        }
    }
}
