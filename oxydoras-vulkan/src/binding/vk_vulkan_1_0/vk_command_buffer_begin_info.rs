use std::ffi::c_void;
use crate::binding::vk_vulkan_1_0::vk_command_buffer_inheritance_info::VkCommandBufferInheritanceInfo;
use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_flags::VkCommandBufferUsageFlags;
use std::marker::PhantomData;
use crate::binding::vk_chain::{VkExtends, chain_next};

#[repr(C)]
#[derive(Debug)]
pub struct VkCommandBufferBeginInfo<'a> {
    pub s_type: VkInfoStructureType,
    p_next: *const c_void,
    pub flags: VkCommandBufferUsageFlags,
    p_inheritance_info: *const VkCommandBufferInheritanceInfo<'a>,
    _marker: PhantomData<&'a ()>,
}

impl<'a> VkCommandBufferBeginInfo<'a> {
    pub fn new(flags: VkCommandBufferUsageFlags) -> Self {
        VkCommandBufferBeginInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO,
            p_next: std::ptr::null(),
            flags,
            p_inheritance_info: std::ptr::null(),
            _marker: PhantomData,
        }
    }

    pub fn flags(mut self, flags: VkCommandBufferUsageFlags) -> Self {
        self.flags = flags;
        self
    }

    /// Ce qu'un command buffer secondaire reprend du primaire. Sans effet pour un command buffer primaire.
    pub fn inheritance_info(mut self, inheritance_info: &'a VkCommandBufferInheritanceInfo<'a>) -> Self {
        self.p_inheritance_info = inheritance_info;
        self
    }

    /// Ajoute une extension à la chaîne `p_next`.
    pub fn push_next<T: VkExtends<Self>>(mut self, next: &'a mut T) -> Self {
        self.p_next = chain_next::<Self, T>(self.p_next, next);
        self
    }
}

impl Default for VkCommandBufferBeginInfo<'_> {
    fn default() -> Self {
        VkCommandBufferBeginInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO,
            p_next: std::ptr::null(),
            flags: VkCommandBufferUsageFlags::default(),
            p_inheritance_info: std::ptr::null(),
            _marker: PhantomData,
        }
    }
}
