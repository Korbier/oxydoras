use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use std::ffi::{c_void};
use std::ptr;
use crate::binding::vk_vulkan_1_0::vk_types::VkDeviceSize;
use std::marker::PhantomData;
use crate::binding::vk_chain::{VkExtends, chain_next};

#[repr(C)]
#[derive(Debug)]
pub struct VkMemoryAllocateInfo<'a> {
    pub s_type: VkInfoStructureType,
    p_next: *const c_void,
    pub allocation_size: VkDeviceSize,
    pub memory_type_index: u32,
    _marker: PhantomData<&'a ()>,
}

impl<'a> VkMemoryAllocateInfo<'a> {
    pub fn allocation_size(mut self, allocation_size: VkDeviceSize) -> Self {
        self.allocation_size = allocation_size;
        self
    }

    pub fn memory_type_index(mut self, memory_type_index: u32) -> Self {
        self.memory_type_index = memory_type_index;
        self
    }

    /// Ajoute une extension à la chaîne `p_next`.
    pub fn push_next<T: VkExtends<Self>>(mut self, next: &'a mut T) -> Self {
        self.p_next = chain_next::<Self, T>(self.p_next, next);
        self
    }
}

impl Default for VkMemoryAllocateInfo<'_> {
    fn default() -> Self {
        VkMemoryAllocateInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO,
            p_next: ptr::null(),
            allocation_size: VkDeviceSize::default(),
            memory_type_index: 0,
            _marker: PhantomData,
        }
    }
}
