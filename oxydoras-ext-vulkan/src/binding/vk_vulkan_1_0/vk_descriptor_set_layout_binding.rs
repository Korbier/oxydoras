use crate::binding::vk_vulkan_1_0::vk_constants::{VkDescriptorType};
use crate::binding::vk_vulkan_1_0::vk_flags::VkShaderStageFlags;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use std::marker::PhantomData;
use std::ptr;

#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct VkDescriptorSetLayoutBinding<'a> {
    pub binding: u32,
    pub descriptor_type: VkDescriptorType,
    descriptor_count: u32,
    pub stage_flags: VkShaderStageFlags,
    p_immutable_samplers: *const VkNonDispatchableHandle,
    _marker: PhantomData<&'a ()>,
}

impl<'a> VkDescriptorSetLayoutBinding<'a> {
    /// Un seul descriptor. `descriptor_count` en demande plusieurs, pour un tableau.
    pub fn new(binding: u32, descriptor_type: VkDescriptorType, stage_flags: VkShaderStageFlags) -> Self {
        Self::default().binding(binding).descriptor_type(descriptor_type).descriptor_count(1).stage_flags(stage_flags)
    }

    pub fn binding(mut self, binding: u32) -> Self {
        self.binding = binding;
        self
    }

    pub fn descriptor_type(mut self, descriptor_type: VkDescriptorType) -> Self {
        self.descriptor_type = descriptor_type;
        self
    }

    /// Retire les samplers donnés à `immutable_samplers` : leur nombre fixe `descriptor_count`.
    pub fn descriptor_count(mut self, descriptor_count: u32) -> Self {
        self.descriptor_count = descriptor_count;
        self.p_immutable_samplers = ptr::null();
        self
    }

    /// Le nombre de descriptors du binding, fixé par `descriptor_count` ou `immutable_samplers`.
    pub fn count(&self) -> u32 {
        self.descriptor_count
    }

    pub fn stage_flags(mut self, stage_flags: VkShaderStageFlags) -> Self {
        self.stage_flags = stage_flags;
        self
    }

    /// Samplers figés dans le layout, un par descripteur : fixe aussi `descriptor_count`.
    pub fn immutable_samplers(mut self, immutable_samplers: &'a [VkNonDispatchableHandle]) -> Self {
        self.descriptor_count = immutable_samplers.len() as _;
        self.p_immutable_samplers = immutable_samplers.as_ptr();
        self
    }
}
