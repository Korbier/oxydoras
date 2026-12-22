use crate::binding::vk_vulkan_1_0::vk_constants::{VkFormat, VkImageLayout, VkInfoStructureType};
use crate::binding::vk_vulkan_1_0::vk_flags::{VkAccessFlags, VkImageAspectFlags};
use std::ffi::{c_void};
use std::ptr;
use crate::binding::constants::miscs::VK_QUEUE_FAMILY_IGNORED;
use crate::binding::vk_vulkan_1_0::vk_image_view_create_info::VkImageSubresourceRange;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;

#[repr(C)]
#[derive(Debug)]
pub struct VkImageMemoryBarrier {
    pub s_type: VkInfoStructureType,
    pub p_next: *const c_void,
    pub src_access_mask: VkAccessFlags,
    pub dst_access_mask: VkAccessFlags,
    pub old_layout: VkImageLayout,
    pub new_layout: VkImageLayout,
    pub src_queue_family_index: u32,
    pub dst_queue_family_index: u32,
    pub image: VkNonDispatchableHandle,
    pub subresource_range: VkImageSubresourceRange,
}

impl VkImageMemoryBarrier {

    pub fn transition_layout(image_handle: VkNonDispatchableHandle, image_format: VkFormat, layer_count: u32, level_count: u32, from: VkImageLayout, to: VkImageLayout) -> Self {

        let mut barrier = VkImageMemoryBarrier{
            image: image_handle,
            old_layout: from,
            new_layout: to,
            src_queue_family_index: VK_QUEUE_FAMILY_IGNORED,
            dst_queue_family_index: VK_QUEUE_FAMILY_IGNORED,
            subresource_range: VkImageSubresourceRange {
                aspect_mask: VkImageAspectFlags::VK_IMAGE_ASPECT_COLOR_BIT,
                layer_count,
                level_count: level_count.max(1),
                ..Default::default()
            },
            ..Default::default()
        };

        if image_format.has_depth_component() {
            barrier.subresource_range.aspect_mask = VkImageAspectFlags::VK_IMAGE_ASPECT_DEPTH_BIT;
            if image_format.has_stencil_component() {
                barrier.subresource_range.aspect_mask |= VkImageAspectFlags::VK_IMAGE_ASPECT_STENCIL_BIT;
            }
        } else {
            barrier.subresource_range.aspect_mask = VkImageAspectFlags::VK_IMAGE_ASPECT_COLOR_BIT;
        }

        barrier

    }

}

impl Default for VkImageMemoryBarrier {

    fn default() -> Self {
        VkImageMemoryBarrier {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_IMAGE_MEMORY_BARRIER,
            p_next: ptr::null(),
            src_access_mask: VkAccessFlags::empty(),
            dst_access_mask: VkAccessFlags::empty(),
            old_layout: VkImageLayout::VK_IMAGE_LAYOUT_UNDEFINED,
            new_layout: VkImageLayout::VK_IMAGE_LAYOUT_UNDEFINED,
            src_queue_family_index: 0,
            dst_queue_family_index: 0,
            image: VkNonDispatchableHandle::null(),
            subresource_range: VkImageSubresourceRange::default(),
        }
    }

}
