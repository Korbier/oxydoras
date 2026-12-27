use std::ffi::c_void;
use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_descriptor_set_layout_binding::VkDescriptorSetLayoutBinding;
use crate::binding::vk_vulkan_1_0::vk_flags::{VkDescriptorSetLayoutCreateFlags};
use std::marker::PhantomData;
use crate::binding::vk_chain::{VkExtends, chain_next};

#[repr(C)]
#[derive(Debug)]
pub struct VkDescriptorSetLayoutCreateInfo<'a> {
    pub s_type: VkInfoStructureType,
    p_next: *const c_void,
    pub flags: VkDescriptorSetLayoutCreateFlags,
    binding_count: u32,
    p_bindings: *const VkDescriptorSetLayoutBinding<'a>,
    _marker: PhantomData<&'a ()>,
}

impl<'a> VkDescriptorSetLayoutCreateInfo<'a> {
    pub fn flags(mut self, flags: VkDescriptorSetLayoutCreateFlags) -> Self {
        self.flags = flags;
        self
    }

    pub fn bindings(mut self, bindings: &'a [VkDescriptorSetLayoutBinding<'a>]) -> Self {
        self.binding_count = bindings.len() as _;
        self.p_bindings = bindings.as_ptr();
        self
    }

    /// Ajoute une extension à la chaîne `p_next`.
    pub fn push_next<T: VkExtends<Self>>(mut self, next: &'a mut T) -> Self {
        self.p_next = chain_next::<Self, T>(self.p_next, next);
        self
    }
}

impl Default for VkDescriptorSetLayoutCreateInfo<'_> {
    fn default() -> Self {
        VkDescriptorSetLayoutCreateInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_CREATE_INFO,
            p_next: std::ptr::null(),
            flags: VkDescriptorSetLayoutCreateFlags::empty(),
            binding_count: 0,
            p_bindings: std::ptr::null(),
            _marker: PhantomData,
        }
    }
}
