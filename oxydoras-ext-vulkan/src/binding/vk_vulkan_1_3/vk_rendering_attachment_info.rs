use std::ffi::c_void;
use crate::binding::vk_vulkan_1_0::vk_constants::{VkAttachmentLoadOp, VkAttachmentStoreOp, VkImageLayout, VkInfoStructureType};
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_types::{VkClearColorValue, VkClearDepthStencilValue, VkClearValue};
use crate::binding::vk_vulkan_1_2::vk_flags::VkResolveModeFlags;

#[repr(C)]
#[derive(Debug)]
pub struct VkRenderingAttachmentInfo {
    pub s_type: VkInfoStructureType,
    p_next: *const c_void,
    pub image_view: VkNonDispatchableHandle,
    pub image_layout: VkImageLayout,
    pub resolve_mode: VkResolveModeFlags,
    pub resolve_image_view: VkNonDispatchableHandle,
    pub resolve_image_layout: VkImageLayout,
    pub load_op: VkAttachmentLoadOp,
    pub store_op: VkAttachmentStoreOp,
    pub clear_value: VkClearValue,
}

impl Default for VkRenderingAttachmentInfo {
    fn default() -> Self {
        VkRenderingAttachmentInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_RENDERING_ATTACHMENT_INFO,
            p_next: std::ptr::null(),
            image_view: VkNonDispatchableHandle::null(),
            image_layout: VkImageLayout::default(),
            resolve_mode: VkResolveModeFlags::VK_RESOLVE_MODE_NONE,
            resolve_image_view: VkNonDispatchableHandle::null(),
            resolve_image_layout: VkImageLayout::VK_IMAGE_LAYOUT_UNDEFINED,
            load_op: VkAttachmentLoadOp::default(),
            store_op: VkAttachmentStoreOp::default(),
            clear_value: VkClearValue::default(),
        }
    }
}

impl VkRenderingAttachmentInfo {
    /// Efface la profondeur à 0, le plus loin : elle est inversée dans tout le projet, 1 étant au plus près. Voir
    /// `PipelineDescription::rendering_depth_attachment_format`.
    pub fn depth(view_handle: VkNonDispatchableHandle) -> VkRenderingAttachmentInfo {
        VkRenderingAttachmentInfo {
            image_view: view_handle,
            image_layout: VkImageLayout::VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL,
            load_op: VkAttachmentLoadOp::VK_ATTACHMENT_LOAD_OP_CLEAR,
            store_op: VkAttachmentStoreOp::VK_ATTACHMENT_STORE_OP_STORE,
            clear_value: VkClearValue { depth_stencil: VkClearDepthStencilValue { depth: 0.0, stencil: 0 } },
            ..Default::default()
        }
    }

    pub fn color(view_handle: VkNonDispatchableHandle, clear_color: [f32; 4]) -> VkRenderingAttachmentInfo {
        VkRenderingAttachmentInfo {
            image_view: view_handle,
            image_layout: VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL,
            load_op: VkAttachmentLoadOp::VK_ATTACHMENT_LOAD_OP_CLEAR,
            store_op: VkAttachmentStoreOp::VK_ATTACHMENT_STORE_OP_STORE,
            clear_value: VkClearValue { color: VkClearColorValue { float32: clear_color } },
            ..Default::default()
        }
    }

    pub fn image_view(mut self, image_view: VkNonDispatchableHandle) -> Self {
        self.image_view = image_view;
        self
    }

    pub fn image_layout(mut self, image_layout: VkImageLayout) -> Self {
        self.image_layout = image_layout;
        self
    }

    pub fn resolve_mode(mut self, resolve_mode: VkResolveModeFlags) -> Self {
        self.resolve_mode = resolve_mode;
        self
    }

    pub fn resolve_image_view(mut self, resolve_image_view: VkNonDispatchableHandle) -> Self {
        self.resolve_image_view = resolve_image_view;
        self
    }

    pub fn resolve_image_layout(mut self, resolve_image_layout: VkImageLayout) -> Self {
        self.resolve_image_layout = resolve_image_layout;
        self
    }

    pub fn load_op(mut self, load_op: VkAttachmentLoadOp) -> Self {
        self.load_op = load_op;
        self
    }

    pub fn store_op(mut self, store_op: VkAttachmentStoreOp) -> Self {
        self.store_op = store_op;
        self
    }

    pub fn clear_value(mut self, clear_value: VkClearValue) -> Self {
        self.clear_value = clear_value;
        self
    }
}
