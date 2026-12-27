use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_flags::VkPipelineLayoutCreateFlags;
use crate::binding::vk_vulkan_1_0::vk_types::VkPushConstantRange;
use std::ffi::c_void;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use std::marker::PhantomData;
use crate::binding::vk_chain::{VkExtends, chain_next};

#[repr(C)]
#[derive(Debug)]
pub struct VkPipelineLayoutCreateInfo<'a> {
    pub s_type: VkInfoStructureType,
    p_next: *const c_void,
    pub flags: VkPipelineLayoutCreateFlags,
    set_layout_count: u32,
    p_set_layouts: *const VkNonDispatchableHandle,
    push_constant_range_count: u32,
    p_push_constant_ranges: *const VkPushConstantRange,
    _marker: PhantomData<&'a ()>,
}

impl<'a> VkPipelineLayoutCreateInfo<'a> {
    pub fn flags(mut self, flags: VkPipelineLayoutCreateFlags) -> Self {
        self.flags = flags;
        self
    }

    pub fn set_layouts(mut self, set_layouts: &'a [VkNonDispatchableHandle]) -> Self {
        self.set_layout_count = set_layouts.len() as _;
        self.p_set_layouts = set_layouts.as_ptr();
        self
    }

    pub fn push_constant_ranges(mut self, push_constant_ranges: &'a [VkPushConstantRange]) -> Self {
        self.push_constant_range_count = push_constant_ranges.len() as _;
        self.p_push_constant_ranges = push_constant_ranges.as_ptr();
        self
    }

    /// Ajoute une extension à la chaîne `p_next`.
    pub fn push_next<T: VkExtends<Self>>(mut self, next: &'a mut T) -> Self {
        self.p_next = chain_next::<Self, T>(self.p_next, next);
        self
    }
}

impl Default for VkPipelineLayoutCreateInfo<'_> {
    fn default() -> Self {
        Self {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_PIPELINE_LAYOUT_CREATE_INFO,
            p_next: std::ptr::null(),
            flags: VkPipelineLayoutCreateFlags::default(),
            set_layout_count: 0,
            p_set_layouts: std::ptr::null(),
            push_constant_range_count: 0,
            p_push_constant_ranges: std::ptr::null(),
            _marker: PhantomData,
        }
    }
}
