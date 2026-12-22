use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use std::ffi::{c_void};
use std::ptr;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;

#[repr(C)]
#[derive(Debug)]
pub struct VkCopyDescriptorSet {
    pub s_type: VkInfoStructureType,
    p_next: *const c_void,
    pub src_set: VkNonDispatchableHandle,
    pub src_binding: u32,
    pub src_array_element: u32,
    pub dst_set: VkNonDispatchableHandle,
    pub dst_binding: u32,
    pub dst_array_element: u32,
    pub descriptor_count: u32,
}

impl VkCopyDescriptorSet {
    pub fn src_set(mut self, src_set: VkNonDispatchableHandle) -> Self {
        self.src_set = src_set;
        self
    }

    pub fn src_binding(mut self, src_binding: u32) -> Self {
        self.src_binding = src_binding;
        self
    }

    pub fn src_array_element(mut self, src_array_element: u32) -> Self {
        self.src_array_element = src_array_element;
        self
    }

    pub fn dst_set(mut self, dst_set: VkNonDispatchableHandle) -> Self {
        self.dst_set = dst_set;
        self
    }

    pub fn dst_binding(mut self, dst_binding: u32) -> Self {
        self.dst_binding = dst_binding;
        self
    }

    pub fn dst_array_element(mut self, dst_array_element: u32) -> Self {
        self.dst_array_element = dst_array_element;
        self
    }

    pub fn descriptor_count(mut self, descriptor_count: u32) -> Self {
        self.descriptor_count = descriptor_count;
        self
    }
}

impl Default for VkCopyDescriptorSet {
    fn default() -> Self {
        VkCopyDescriptorSet {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_COPY_DESCRIPTOR_SET,
            p_next: ptr::null(),
            src_set: VkNonDispatchableHandle::null(),
            src_binding: 0,
            src_array_element: 0,
            dst_set: VkNonDispatchableHandle::null(),
            dst_binding: 0,
            dst_array_element: 0,
            descriptor_count: 0,
        }
    }
}
