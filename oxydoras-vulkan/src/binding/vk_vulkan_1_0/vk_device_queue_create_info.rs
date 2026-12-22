use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_flags::VkDeviceQueueCreateFlags;
use std::ffi::c_void;
use std::ptr;
use std::marker::PhantomData;
use crate::binding::vk_chain::{VkExtends, chain_next};

#[repr(C)]
#[derive(Debug)]
pub struct VkDeviceQueueCreateInfo<'a> {
    pub s_type: VkInfoStructureType,
    p_next: *const c_void,
    pub flags: VkDeviceQueueCreateFlags,
    pub queue_family_index: u32,
    queue_count: u32,
    p_queue_priorities: *const f32,
    _marker: PhantomData<&'a ()>,
}

impl<'a> VkDeviceQueueCreateInfo<'a> {
    pub fn flags(mut self, flags: VkDeviceQueueCreateFlags) -> Self {
        self.flags = flags;
        self
    }

    pub fn queue_family_index(mut self, queue_family_index: u32) -> Self {
        self.queue_family_index = queue_family_index;
        self
    }

    /// Une priorité par queue à créer : fixe aussi `queue_count`.
    pub fn queue_priorities(mut self, queue_priorities: &'a [f32]) -> Self {
        self.queue_count = queue_priorities.len() as _;
        self.p_queue_priorities = queue_priorities.as_ptr();
        self
    }

    /// Ajoute une extension à la chaîne `p_next`.
    pub fn push_next<T: VkExtends<Self>>(mut self, next: &'a mut T) -> Self {
        self.p_next = chain_next::<Self, T>(self.p_next, next);
        self
    }
}

impl Default for VkDeviceQueueCreateInfo<'_> {
    fn default() -> Self {
        VkDeviceQueueCreateInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_DEVICE_QUEUE_CREATE_INFO,
            p_next: ptr::null(),
            flags: VkDeviceQueueCreateFlags::default(),
            queue_family_index: 0,
            queue_count: 0,
            p_queue_priorities: ptr::null(),
            _marker: PhantomData,
        }
    }
}
