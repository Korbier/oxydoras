use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_flags::VkAccessFlags;
use std::ffi::{c_void};
use std::ptr;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_types::VkDeviceSize;

#[repr(C)]
#[derive(Debug)]
pub struct VkBufferMemoryBarrier {
    pub s_type: VkInfoStructureType,
    p_next: *const c_void,
    pub src_access_mask: VkAccessFlags,
    pub dst_access_mask: VkAccessFlags,
    pub src_queue_family_index: u32,
    pub dst_queue_family_index: u32,
    pub buffer: VkNonDispatchableHandle,
    pub offset: VkDeviceSize,
    pub size: VkDeviceSize,
}

impl VkBufferMemoryBarrier {
    pub fn src_access_mask(mut self, src_access_mask: VkAccessFlags) -> Self {
        self.src_access_mask = src_access_mask;
        self
    }

    pub fn dst_access_mask(mut self, dst_access_mask: VkAccessFlags) -> Self {
        self.dst_access_mask = dst_access_mask;
        self
    }

    pub fn src_queue_family_index(mut self, src_queue_family_index: u32) -> Self {
        self.src_queue_family_index = src_queue_family_index;
        self
    }

    pub fn dst_queue_family_index(mut self, dst_queue_family_index: u32) -> Self {
        self.dst_queue_family_index = dst_queue_family_index;
        self
    }

    pub fn buffer(mut self, buffer: VkNonDispatchableHandle) -> Self {
        self.buffer = buffer;
        self
    }

    pub fn offset(mut self, offset: VkDeviceSize) -> Self {
        self.offset = offset;
        self
    }

    pub fn size(mut self, size: VkDeviceSize) -> Self {
        self.size = size;
        self
    }
}

impl Default for VkBufferMemoryBarrier {
    fn default() -> Self {
        VkBufferMemoryBarrier {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_BUFFER_MEMORY_BARRIER,
            p_next: ptr::null(),
            src_access_mask: VkAccessFlags::empty(),
            dst_access_mask: VkAccessFlags::empty(),
            src_queue_family_index: 0,
            dst_queue_family_index: 0,
            buffer: VkNonDispatchableHandle::null(),
            offset: 0,
            size: 0,
        }
    }
}
