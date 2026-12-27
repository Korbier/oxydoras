use std::ffi::c_void;
use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_types::VkRect2D;
use crate::binding::vk_vulkan_1_3::vk_flags::VkRenderingFlags;
use crate::binding::vk_vulkan_1_3::vk_rendering_attachment_info::VkRenderingAttachmentInfo;
use std::marker::PhantomData;
use crate::binding::vk_chain::{VkExtends, chain_next};

#[repr(C)]
#[derive(Debug)]
pub struct VkRenderingInfo<'a> {
    pub s_type: VkInfoStructureType,
    p_next: *const c_void,
    pub flags: VkRenderingFlags,
    pub render_area: VkRect2D,
    pub layer_count: u32,
    pub view_mask: u32,
    color_attachment_count: u32,
    p_color_attachments: *const VkRenderingAttachmentInfo,
    p_depth_attachment: *const VkRenderingAttachmentInfo,
    p_stencil_attachment: *const VkRenderingAttachmentInfo,
    _marker: PhantomData<&'a ()>,
}

impl<'a> VkRenderingInfo<'a> {
    pub fn flags(mut self, flags: VkRenderingFlags) -> Self {
        self.flags = flags;
        self
    }

    pub fn render_area(mut self, render_area: VkRect2D) -> Self {
        self.render_area = render_area;
        self
    }

    pub fn layer_count(mut self, layer_count: u32) -> Self {
        self.layer_count = layer_count;
        self
    }

    pub fn view_mask(mut self, view_mask: u32) -> Self {
        self.view_mask = view_mask;
        self
    }

    pub fn color_attachments(mut self, color_attachments: &'a [VkRenderingAttachmentInfo]) -> Self {
        self.color_attachment_count = color_attachments.len() as _;
        self.p_color_attachments = color_attachments.as_ptr();
        self
    }

    pub fn depth_attachment(mut self, depth_attachment: &'a VkRenderingAttachmentInfo) -> Self {
        self.p_depth_attachment = depth_attachment;
        self
    }

    pub fn stencil_attachment(mut self, stencil_attachment: &'a VkRenderingAttachmentInfo) -> Self {
        self.p_stencil_attachment = stencil_attachment;
        self
    }

    /// Ajoute une extension à la chaîne `p_next`.
    pub fn push_next<T: VkExtends<Self>>(mut self, next: &'a mut T) -> Self {
        self.p_next = chain_next::<Self, T>(self.p_next, next);
        self
    }
}

impl Default for VkRenderingInfo<'_> {
    fn default() -> Self {
        VkRenderingInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_RENDERING_INFO,
            p_next: std::ptr::null(),
            flags: VkRenderingFlags::empty(),
            render_area: VkRect2D::default(),
            layer_count: 1,
            view_mask: 0,
            color_attachment_count: 0,
            p_color_attachments: std::ptr::null(),
            p_depth_attachment: std::ptr::null(),
            p_stencil_attachment: std::ptr::null(),
            _marker: PhantomData,
        }
    }
}
