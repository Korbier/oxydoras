use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_flags::{VkDescriptorPoolCreateFlags};
use std::ffi::{c_void};
use std::ptr;
use crate::binding::vk_vulkan_1_0::vk_types::{VkDescriptorPoolSize};
use std::marker::PhantomData;
use crate::binding::vk_chain::{VkExtends, chain_next};

#[repr(C)]
#[derive(Debug)]
pub struct VkDescriptorPoolCreateInfo<'a> {
    pub s_type: VkInfoStructureType,
    p_next: *const c_void,
    pub flags: VkDescriptorPoolCreateFlags,
    pub max_sets: u32,
    pool_size_count: u32,
    p_pool_sizes: *const VkDescriptorPoolSize,
    _marker: PhantomData<&'a ()>,
}

impl<'a> VkDescriptorPoolCreateInfo<'a> {
    pub fn flags(mut self, flags: VkDescriptorPoolCreateFlags) -> Self {
        self.flags = flags;
        self
    }

    pub fn max_sets(mut self, max_sets: u32) -> Self {
        self.max_sets = max_sets;
        self
    }

    pub fn pool_sizes(mut self, pool_sizes: &'a [VkDescriptorPoolSize]) -> Self {
        self.pool_size_count = pool_sizes.len() as _;
        self.p_pool_sizes = pool_sizes.as_ptr();
        self
    }

    /// Ajoute une extension à la chaîne `p_next`.
    pub fn push_next<T: VkExtends<Self>>(mut self, next: &'a mut T) -> Self {
        self.p_next = chain_next::<Self, T>(self.p_next, next);
        self
    }
}

impl Default for VkDescriptorPoolCreateInfo<'_> {
    fn default() -> Self {
        VkDescriptorPoolCreateInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_DESCRIPTOR_POOL_CREATE_INFO,
            p_next: ptr::null(),
            flags: VkDescriptorPoolCreateFlags::default(),
            max_sets: 0,
            pool_size_count: 0,
            p_pool_sizes: ptr::null(),
            _marker: PhantomData,
        }
    }
}
