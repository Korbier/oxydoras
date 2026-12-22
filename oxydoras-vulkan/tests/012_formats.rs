//! Exemple : changer la disposition d'une image selon son format. Ces tests n'ont pas besoin de pilote Vulkan.
//!
//! Une barrière vise un aspect de l'image : la couleur, la profondeur ou le stencil. `transition_layout` le déduit du
//! format.

use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkFormat, VkImageLayout};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_flags::VkImageAspectFlags;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_image_memory_barrier::VkImageMemoryBarrier;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;

fn aspect(format: VkFormat) -> VkImageAspectFlags {
    let (avant, apres) = (VkImageLayout::VK_IMAGE_LAYOUT_UNDEFINED, VkImageLayout::VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL);
    VkImageMemoryBarrier::transition_layout(VkNonDispatchableHandle::null(), format, 1, 1, avant, apres).subresource_range.aspect_mask
}

#[test]
fn deduit_l_aspect_du_format() {
    let (couleur, profondeur, stencil) = (VkImageAspectFlags::VK_IMAGE_ASPECT_COLOR_BIT, VkImageAspectFlags::VK_IMAGE_ASPECT_DEPTH_BIT, VkImageAspectFlags::VK_IMAGE_ASPECT_STENCIL_BIT);

    assert_eq!(aspect(VkFormat::VK_FORMAT_R8G8B8A8_UNORM), couleur);
    assert_eq!(aspect(VkFormat::VK_FORMAT_D32_SFLOAT), profondeur);
    assert_eq!(aspect(VkFormat::VK_FORMAT_D24_UNORM_S8_UINT), profondeur | stencil);
    assert_eq!(aspect(VkFormat::VK_FORMAT_S8_UINT), stencil);
}
