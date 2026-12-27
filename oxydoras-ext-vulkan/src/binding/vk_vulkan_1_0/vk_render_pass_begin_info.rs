use std::ffi::c_void;
use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_types::{VkClearValue, VkRect2D};
use std::marker::PhantomData;
use crate::binding::vk_chain::{VkExtends, chain_next};

#[repr(C)]
#[derive(Debug)]
pub struct VkRenderPassBeginInfo<'a> {
    pub s_type: VkInfoStructureType,
    p_next: *const c_void,
    pub render_pass: VkNonDispatchableHandle,
    pub framebuffer: VkNonDispatchableHandle,
    pub render_area: VkRect2D,
    clear_value_count: u32,
    p_clear_values: *const VkClearValue,
    _marker: PhantomData<&'a ()>,
}

impl<'a> VkRenderPassBeginInfo<'a> {
    pub fn render_pass(mut self, render_pass: VkNonDispatchableHandle) -> Self {
        self.render_pass = render_pass;
        self
    }

    pub fn framebuffer(mut self, framebuffer: VkNonDispatchableHandle) -> Self {
        self.framebuffer = framebuffer;
        self
    }

    pub fn render_area(mut self, render_area: VkRect2D) -> Self {
        self.render_area = render_area;
        self
    }

    pub fn clear_values(mut self, clear_values: &'a [VkClearValue]) -> Self {
        self.clear_value_count = clear_values.len() as _;
        self.p_clear_values = clear_values.as_ptr();
        self
    }

    /// Ajoute une extension à la chaîne `p_next`.
    pub fn push_next<T: VkExtends<Self>>(mut self, next: &'a mut T) -> Self {
        self.p_next = chain_next::<Self, T>(self.p_next, next);
        self
    }
}

impl Default for VkRenderPassBeginInfo<'_> {
    fn default() -> Self {
        VkRenderPassBeginInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_RENDER_PASS_BEGIN_INFO,
            p_next: std::ptr::null(),
            render_pass: VkNonDispatchableHandle::default(),
            framebuffer: VkNonDispatchableHandle::default(),
            render_area: VkRect2D::default(),
            clear_value_count: u32::default(),
            p_clear_values: std::ptr::null(),
            _marker: PhantomData,
        }
    }
}
