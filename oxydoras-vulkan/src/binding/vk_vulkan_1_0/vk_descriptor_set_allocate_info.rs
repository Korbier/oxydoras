use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use std::ffi::{c_void};
use std::ptr;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use std::marker::PhantomData;
use crate::binding::vk_chain::{VkExtends, chain_next};

#[repr(C)]
#[derive(Debug)]
pub struct VkDescriptorSetAllocateInfo<'a> {
    pub s_type: VkInfoStructureType,
    p_next: *const c_void,
    pub descriptor_pool: VkNonDispatchableHandle,
    descriptor_set_count: u32,
    p_set_layouts: *const VkNonDispatchableHandle,
    _marker: PhantomData<&'a ()>,
}

impl<'a> VkDescriptorSetAllocateInfo<'a> {
    pub fn descriptor_pool(mut self, descriptor_pool: VkNonDispatchableHandle) -> Self {
        self.descriptor_pool = descriptor_pool;
        self
    }

    pub fn set_layouts(mut self, set_layouts: &'a [VkNonDispatchableHandle]) -> Self {
        self.descriptor_set_count = set_layouts.len() as _;
        self.p_set_layouts = set_layouts.as_ptr();
        self
    }

    /// Nombre de sets que Vulkan va écrire.
    pub(crate) fn descriptor_set_count(&self) -> u32 {
        self.descriptor_set_count
    }

    /// Ajoute une extension à la chaîne `p_next`.
    pub fn push_next<T: VkExtends<Self>>(mut self, next: &'a mut T) -> Self {
        self.p_next = chain_next::<Self, T>(self.p_next, next);
        self
    }
}

impl Default for VkDescriptorSetAllocateInfo<'_> {
    fn default() -> Self {
        VkDescriptorSetAllocateInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_DESCRIPTOR_SET_ALLOCATE_INFO,
            p_next: ptr::null(),
            descriptor_pool: VkNonDispatchableHandle::default(),
            descriptor_set_count: 0,
            p_set_layouts: ptr::null(),
            _marker: PhantomData,
        }
    }
}
