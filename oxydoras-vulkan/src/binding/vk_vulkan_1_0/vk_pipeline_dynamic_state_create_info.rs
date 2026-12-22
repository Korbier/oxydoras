use crate::binding::vk_vulkan_1_0::vk_constants::{VkDynamicState, VkInfoStructureType};
use crate::binding::vk_vulkan_1_0::vk_flags::VkPipelineDynamicStateCreateFlags;
use std::ffi::c_void;
use std::marker::PhantomData;
use crate::binding::vk_chain::{VkExtends, chain_next};

#[repr(C)]
#[derive(Debug)]
pub struct VkPipelineDynamicStateCreateInfo<'a> {
    pub s_type: VkInfoStructureType,
    p_next: *const c_void,
    pub flags: VkPipelineDynamicStateCreateFlags,
    dynamic_state_count: u32,
    p_dynamic_states: *const VkDynamicState,
    _marker: PhantomData<&'a ()>,
}

impl<'a> VkPipelineDynamicStateCreateInfo<'a> {
    pub fn flags(mut self, flags: VkPipelineDynamicStateCreateFlags) -> Self {
        self.flags = flags;
        self
    }

    pub fn dynamic_states(mut self, dynamic_states: &'a [VkDynamicState]) -> Self {
        self.dynamic_state_count = dynamic_states.len() as _;
        self.p_dynamic_states = dynamic_states.as_ptr();
        self
    }

    /// Ajoute une extension à la chaîne `p_next`.
    pub fn push_next<T: VkExtends<Self>>(mut self, next: &'a mut T) -> Self {
        self.p_next = chain_next::<Self, T>(self.p_next, next);
        self
    }
}

impl Default for VkPipelineDynamicStateCreateInfo<'_> {
    fn default() -> Self {
        VkPipelineDynamicStateCreateInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_PIPELINE_DYNAMIC_STATE_CREATE_INFO,
            p_next: std::ptr::null(),
            flags: VkPipelineDynamicStateCreateFlags::empty(),
            dynamic_state_count: 0,
            p_dynamic_states: std::ptr::null(),
            _marker: PhantomData,
        }
    }
}
