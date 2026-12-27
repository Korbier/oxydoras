use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_flags::{VkFramebufferCreateFlags};
use std::ffi::c_void;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use std::marker::PhantomData;
use crate::binding::vk_chain::{VkExtends, chain_next};

#[repr(C)]
#[derive(Debug)]
pub struct VkFramebufferCreateInfo<'a> {
    pub s_type: VkInfoStructureType,
    p_next: *const c_void,
    pub flags: VkFramebufferCreateFlags,
    pub render_pass: VkNonDispatchableHandle,
    attachment_count: u32,
    p_attachments: *const VkNonDispatchableHandle,
    pub width: u32,
    pub height: u32,
    pub layers: u32,
    _marker: PhantomData<&'a ()>,
}

impl<'a> VkFramebufferCreateInfo<'a> {
    pub fn flags(mut self, flags: VkFramebufferCreateFlags) -> Self {
        self.flags = flags;
        self
    }

    pub fn render_pass(mut self, render_pass: VkNonDispatchableHandle) -> Self {
        self.render_pass = render_pass;
        self
    }

    pub fn attachments(mut self, attachments: &'a [VkNonDispatchableHandle]) -> Self {
        self.attachment_count = attachments.len() as _;
        self.p_attachments = attachments.as_ptr();
        self
    }

    pub fn width(mut self, width: u32) -> Self {
        self.width = width;
        self
    }

    pub fn height(mut self, height: u32) -> Self {
        self.height = height;
        self
    }

    pub fn layers(mut self, layers: u32) -> Self {
        self.layers = layers;
        self
    }

    /// Ajoute une extension à la chaîne `p_next`.
    pub fn push_next<T: VkExtends<Self>>(mut self, next: &'a mut T) -> Self {
        self.p_next = chain_next::<Self, T>(self.p_next, next);
        self
    }
}

impl Default for VkFramebufferCreateInfo<'_> {
    fn default() -> Self {
        Self {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_FRAMEBUFFER_CREATE_INFO,
            p_next: std::ptr::null(),
            flags: VkFramebufferCreateFlags::default(),
            render_pass: VkNonDispatchableHandle::default(),
            attachment_count: u32::default(),
            p_attachments: std::ptr::null(),
            width: u32::default(),
            height: u32::default(),
            layers: u32::default(),
            _marker: PhantomData,
        }
    }
}
