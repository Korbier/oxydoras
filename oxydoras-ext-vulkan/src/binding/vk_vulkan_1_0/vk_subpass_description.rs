use crate::binding::vk_vulkan_1_0::vk_attachment_reference::VkAttachmentReference;
use crate::binding::vk_vulkan_1_0::vk_constants::VkPipelineBindPoint;
use crate::binding::vk_vulkan_1_0::vk_flags::VkSubpassDescriptionFlagBits;
use std::marker::PhantomData;

#[repr(C)]
#[derive(Debug)]
pub struct VkSubpassDescription<'a> {
    pub flags: VkSubpassDescriptionFlagBits,
    pub pipeline_bind_point: VkPipelineBindPoint,
    input_attachment_count: u32,
    p_input_attachments: *const VkAttachmentReference,
    color_attachment_count: u32,
    p_color_attachments: *const VkAttachmentReference,
    p_resolve_attachments: *const VkAttachmentReference,
    p_depth_stencil_attachment: *const VkAttachmentReference,
    preserve_attachment_count: u32,
    p_preserve_attachments: *const u32,
    _marker: PhantomData<&'a ()>,
}

impl<'a> VkSubpassDescription<'a> {
    pub fn flags(mut self, flags: VkSubpassDescriptionFlagBits) -> Self {
        self.flags = flags;
        self
    }

    pub fn pipeline_bind_point(mut self, pipeline_bind_point: VkPipelineBindPoint) -> Self {
        self.pipeline_bind_point = pipeline_bind_point;
        self
    }

    pub fn input_attachments(mut self, input_attachments: &'a [VkAttachmentReference]) -> Self {
        self.input_attachment_count = input_attachments.len() as _;
        self.p_input_attachments = input_attachments.as_ptr();
        self
    }

    /// Attachments de couleur, sans resolve.
    pub fn color_attachments(mut self, color_attachments: &'a [VkAttachmentReference]) -> Self {
        self.color_attachment_count = color_attachments.len() as _;
        self.p_color_attachments = color_attachments.as_ptr();
        self.p_resolve_attachments = std::ptr::null();
        self
    }

    /// Attachments de couleur, chacun avec celui qui reçoit son resolve.
    ///
    /// # Panics
    /// Si les deux slices n'ont pas la même longueur : Vulkan lirait au-delà de la plus courte.
    pub fn color_attachments_with_resolve(mut self, color_attachments: &'a [VkAttachmentReference], resolve_attachments: &'a [VkAttachmentReference]) -> Self {
        assert_eq!(color_attachments.len(), resolve_attachments.len(), "il faut un resolve par attachment de couleur");
        self = self.color_attachments(color_attachments);
        self.p_resolve_attachments = resolve_attachments.as_ptr();
        self
    }

    pub fn depth_stencil_attachment(mut self, depth_stencil_attachment: &'a VkAttachmentReference) -> Self {
        self.p_depth_stencil_attachment = depth_stencil_attachment;
        self
    }

    pub fn preserve_attachments(mut self, preserve_attachments: &'a [u32]) -> Self {
        self.preserve_attachment_count = preserve_attachments.len() as _;
        self.p_preserve_attachments = preserve_attachments.as_ptr();
        self
    }
}

impl Default for VkSubpassDescription<'_> {
    fn default() -> Self {
        VkSubpassDescription {
            flags: VkSubpassDescriptionFlagBits::default(),
            pipeline_bind_point: VkPipelineBindPoint::VK_PIPELINE_BIND_POINT_GRAPHICS,
            input_attachment_count: 0,
            p_input_attachments: std::ptr::null(),
            color_attachment_count: 0,
            p_color_attachments: std::ptr::null(),
            p_resolve_attachments: std::ptr::null(),
            p_depth_stencil_attachment: std::ptr::null(),
            preserve_attachment_count: 0,
            p_preserve_attachments: std::ptr::null(),
            _marker: PhantomData,
        }
    }
}
