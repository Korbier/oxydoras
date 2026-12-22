use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_flags::VkDeviceQueueCreateFlags;
use std::ffi::c_void;
use std::ptr;

#[repr(C)]
#[derive(Debug)]
pub struct VkDeviceQueueCreateInfo {
    pub s_type: VkInfoStructureType,
    pub p_next: *const c_void,
    pub flags: VkDeviceQueueCreateFlags,
    pub queue_family_index: u32,
    pub queue_count: u32,
    pub p_queue_priorities: *const f32,
}

impl VkDeviceQueueCreateInfo {
    pub fn flags(mut self, flags: VkDeviceQueueCreateFlags) -> Self {
        self.flags = flags;
        self
    }

    pub fn queue_family_index(mut self, queue_family_index: u32) -> Self {
        self.queue_family_index = queue_family_index;
        self
    }

    pub fn queue_count(mut self, queue_count: u32) -> Self {
        self.queue_count = queue_count;
        self
    }

    pub fn p_queue_priorities(mut self, p_queue_priorities: *const f32) -> Self {
        self.p_queue_priorities = p_queue_priorities;
        self
    }
}

impl Default for VkDeviceQueueCreateInfo {
    fn default() -> Self {
        VkDeviceQueueCreateInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_DEVICE_QUEUE_CREATE_INFO,
            p_next: ptr::null(),
            flags: VkDeviceQueueCreateFlags::default(),
            queue_family_index: 0,
            queue_count: 0,
            p_queue_priorities: ptr::null(),
        }
    }
}
