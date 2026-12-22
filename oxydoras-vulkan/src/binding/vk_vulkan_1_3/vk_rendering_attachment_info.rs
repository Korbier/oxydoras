use std::ffi::c_void;
use crate::binding::vk_vulkan_1_0::vk_constants::{VkAttachmentLoadOp, VkAttachmentStoreOp, VkImageLayout, VkInfoStructureType};
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_types::{VkClearColorValue, VkClearDepthStencilValue, VkClearValue};
use crate::binding::vk_vulkan_1_2::vk_flags::VkResolveModeFlags;

#[repr(C)]
#[derive(Debug)]
pub struct VkRenderingAttachmentInfo {
    pub s_type: VkInfoStructureType,
    pub p_next: *const c_void,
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
    pub fn depth(view_handle: VkNonDispatchableHandle) -> VkRenderingAttachmentInfo {
        VkRenderingAttachmentInfo {
            image_view: view_handle,
            image_layout: VkImageLayout::VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL,
            load_op: VkAttachmentLoadOp::VK_ATTACHMENT_LOAD_OP_CLEAR,
            store_op: VkAttachmentStoreOp::VK_ATTACHMENT_STORE_OP_STORE,
            clear_value: VkClearValue { depth_stencil: VkClearDepthStencilValue { depth: 1.0, stencil: 0 } },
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
}
