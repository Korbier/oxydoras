use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_flags::VkAccessFlags;
use std::ffi::{c_void};
use std::ptr;

#[repr(C)]
#[derive(Debug)]
pub struct VkMemoryBarrier {
    pub s_type: VkInfoStructureType,
    p_next: *const c_void,
    pub src_access_mask: VkAccessFlags,
    pub dst_access_mask: VkAccessFlags,
}

impl VkMemoryBarrier {
    pub fn src_access_mask(mut self, src_access_mask: VkAccessFlags) -> Self {
        self.src_access_mask = src_access_mask;
        self
    }

    pub fn dst_access_mask(mut self, dst_access_mask: VkAccessFlags) -> Self {
        self.dst_access_mask = dst_access_mask;
        self
    }
}

impl Default for VkMemoryBarrier {
    fn default() -> Self {
        VkMemoryBarrier {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_MEMORY_BARRIER,
            p_next: ptr::null(),
            src_access_mask: VkAccessFlags::empty(),
            dst_access_mask: VkAccessFlags::empty(),
        }
    }
}
