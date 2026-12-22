use std::ffi::c_void;
use crate::binding::vk_vulkan_1_0::vk_constants:: VkInfoStructureType;
use crate::binding::vk_vulkan_1_2::vk_flags::VkDescriptorBindingFlags;
use std::marker::PhantomData;
use crate::binding::vk_chain::{impl_extends, impl_tagged_structure};
use crate::binding::vk_vulkan_1_0::vk_descriptor_set_layout_create_info::VkDescriptorSetLayoutCreateInfo;

#[repr(C)]
#[derive(Debug)]
pub struct VkDescriptorSetLayoutBindingFlagsCreateInfo<'a> {
    pub s_type: VkInfoStructureType,
    p_next: *const c_void,
    binding_count: u32,
    binding_flags: *const VkDescriptorBindingFlags,
    _marker: PhantomData<&'a ()>,
}

impl<'a> VkDescriptorSetLayoutBindingFlagsCreateInfo<'a> {
    /// Un élément par binding du layout, dans le même ordre.
    pub fn binding_flags(mut self, binding_flags: &'a [VkDescriptorBindingFlags]) -> Self {
        self.binding_count = binding_flags.len() as _;
        self.binding_flags = binding_flags.as_ptr();
        self
    }
}

impl Default for VkDescriptorSetLayoutBindingFlagsCreateInfo<'_> {
    fn default() -> Self {
        VkDescriptorSetLayoutBindingFlagsCreateInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_BINDING_FLAGS_CREATE_INFO,
            p_next: std::ptr::null(),
            binding_count: 0,
            binding_flags: std::ptr::null(),
            _marker: PhantomData,
        }
    }
}

impl_tagged_structure!(VkDescriptorSetLayoutBindingFlagsCreateInfo);
impl_extends!(VkDescriptorSetLayoutBindingFlagsCreateInfo => VkDescriptorSetLayoutCreateInfo);
