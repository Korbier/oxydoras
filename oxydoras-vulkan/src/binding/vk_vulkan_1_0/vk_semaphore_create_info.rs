use std::ffi::c_void;
use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_flags::VkSemaphoreCreateFlags;
use std::marker::PhantomData;
use crate::binding::vk_chain::{VkExtends, chain_next};

#[repr(C)]
#[derive(Debug)]
pub struct VkSemaphoreCreateInfo<'a> {
    pub s_type: VkInfoStructureType,
    p_next: *const c_void,
    pub flags: VkSemaphoreCreateFlags,
    _marker: PhantomData<&'a ()>,
}

impl<'a> VkSemaphoreCreateInfo<'a> {
    pub fn flags(mut self, flags: VkSemaphoreCreateFlags) -> Self {
        self.flags = flags;
        self
    }

    /// Ajoute une extension à la chaîne `p_next`.
    pub fn push_next<T: VkExtends<Self>>(mut self, next: &'a mut T) -> Self {
        self.p_next = chain_next::<Self, T>(self.p_next, next);
        self
    }
}

impl Default for VkSemaphoreCreateInfo<'_> {
    fn default() -> Self {
        VkSemaphoreCreateInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_SEMAPHORE_CREATE_INFO,
            p_next: std::ptr::null(),
            flags: VkSemaphoreCreateFlags::default(),
            _marker: PhantomData,
        }
    }
}
