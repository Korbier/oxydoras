//! Exemple : changer la disposition d'une image selon son format. Ces tests n'ont pas besoin de pilote Vulkan.
//!
//! Une barrière vise un aspect de l'image : la couleur, la profondeur ou le stencil. `transition_layout` le déduit du
//! format.

use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkFormat, VkImageLayout};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_flags::VkImageAspectFlags;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_image_memory_barrier::VkImageMemoryBarrier;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;

fn aspect(format: VkFormat) -> VkImageAspectFlags {
    let (old_layout, new_layout) = (VkImageLayout::VK_IMAGE_LAYOUT_UNDEFINED, VkImageLayout::VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL);
    VkImageMemoryBarrier::transition_layout(VkNonDispatchableHandle::null(), format, 1, 1, old_layout, new_layout).subresource_range.aspect_mask
}

#[test]
fn deduces_the_aspect_from_the_format() {
    let (color, depth, stencil) = (VkImageAspectFlags::VK_IMAGE_ASPECT_COLOR_BIT, VkImageAspectFlags::VK_IMAGE_ASPECT_DEPTH_BIT, VkImageAspectFlags::VK_IMAGE_ASPECT_STENCIL_BIT);

    assert_eq!(aspect(VkFormat::VK_FORMAT_R8G8B8A8_UNORM), color);
    assert_eq!(aspect(VkFormat::VK_FORMAT_D32_SFLOAT), depth);
    assert_eq!(aspect(VkFormat::VK_FORMAT_D24_UNORM_S8_UINT), depth | stencil);
    assert_eq!(aspect(VkFormat::VK_FORMAT_S8_UINT), stencil);
}
