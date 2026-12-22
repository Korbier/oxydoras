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
    p_next: *const c_void,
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
        let mut barrier = VkImageMemoryBarrier {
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

    pub fn src_access_mask(mut self, src_access_mask: VkAccessFlags) -> Self {
        self.src_access_mask = src_access_mask;
        self
    }

    pub fn dst_access_mask(mut self, dst_access_mask: VkAccessFlags) -> Self {
        self.dst_access_mask = dst_access_mask;
        self
    }

    pub fn old_layout(mut self, old_layout: VkImageLayout) -> Self {
        self.old_layout = old_layout;
        self
    }

    pub fn new_layout(mut self, new_layout: VkImageLayout) -> Self {
        self.new_layout = new_layout;
        self
    }

    pub fn src_queue_family_index(mut self, src_queue_family_index: u32) -> Self {
        self.src_queue_family_index = src_queue_family_index;
        self
    }

    pub fn dst_queue_family_index(mut self, dst_queue_family_index: u32) -> Self {
        self.dst_queue_family_index = dst_queue_family_index;
        self
    }

    pub fn image(mut self, image: VkNonDispatchableHandle) -> Self {
        self.image = image;
        self
    }

    pub fn subresource_range(mut self, subresource_range: VkImageSubresourceRange) -> Self {
        self.subresource_range = subresource_range;
        self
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
