use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_flags::{VkBufferUsageFlags};
use std::ffi::{c_void};
use std::ptr;
use crate::binding::vk_extension::vk_khr_swapchain::vk_types::VkSharingMode;
use crate::binding::vk_vulkan_1_0::vk_types::VkDeviceSize;
use std::marker::PhantomData;
use crate::binding::vk_chain::{VkExtends, chain_next};

#[repr(C)]
#[derive(Debug)]
pub struct VkBufferCreateInfo<'a> {
    pub s_type: VkInfoStructureType,
    p_next: *const c_void,
    pub flags: VkBufferUsageFlags,
    pub size: VkDeviceSize,
    pub usage: VkBufferUsageFlags,
    pub sharing_mode: VkSharingMode,
    queue_family_index_count: u32,
    p_queue_family_indices: *const u32,
    _marker: PhantomData<&'a ()>,
}

impl<'a> VkBufferCreateInfo<'a> {
    pub fn flags(mut self, flags: VkBufferUsageFlags) -> Self {
        self.flags = flags;
        self
    }

    pub fn size(mut self, size: VkDeviceSize) -> Self {
        self.size = size;
        self
    }

    pub fn usage(mut self, usage: VkBufferUsageFlags) -> Self {
        self.usage = usage;
        self
    }

    pub fn sharing_mode(mut self, sharing_mode: VkSharingMode) -> Self {
        self.sharing_mode = sharing_mode;
        self
    }

    pub fn queue_family_indices(mut self, queue_family_indices: &'a [u32]) -> Self {
        self.queue_family_index_count = queue_family_indices.len() as _;
        self.p_queue_family_indices = queue_family_indices.as_ptr();
        self
    }

    /// Ajoute une extension à la chaîne `p_next`.
    pub fn push_next<T: VkExtends<Self>>(mut self, next: &'a mut T) -> Self {
        self.p_next = chain_next::<Self, T>(self.p_next, next);
        self
    }
}

impl Default for VkBufferCreateInfo<'_> {
    fn default() -> Self {
        VkBufferCreateInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO,
            p_next: ptr::null(),
            flags: VkBufferUsageFlags::default(),
            size: VkDeviceSize::default(),
            usage: VkBufferUsageFlags::default(),
            sharing_mode: VkSharingMode::VK_SHARING_MODE_EXCLUSIVE,
            queue_family_index_count: 0,
            p_queue_family_indices: ptr::null(),
            _marker: PhantomData,
        }
    }
}
