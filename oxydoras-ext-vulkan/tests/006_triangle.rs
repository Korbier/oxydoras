//! Exemple : dessiner un triangle sans fenêtre, puis vérifier ses pixels.
//!
//! Le dessin lui-même est dans `common/triangle.rs`, partagé avec l'exemple `triangle`, qui ouvre une fenêtre.

mod common;

use common::{TestContext, Image, Triangle};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_constants::VkImageLayout;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_flags::{VkAccessFlags, VkDependencyFlags, VkPipelineStageFlags};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_image_memory_barrier::VkImageMemoryBarrier;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_types::VkExtent2D;

#[test]
fn draws_a_triangle() {
    let context = TestContext::new();
    let vk = context.vulkan.v1_0();

    let image = Image::new(&context, VkExtent2D::new(64, 64));
    let triangle = Triangle::new(&context, Image::FORMAT);

    context.execute(|commands| {
        // Une image neuve n'a pas de disposition : la barrière la prépare pour le rendu.
        let mut to_rendering = VkImageMemoryBarrier::transition_layout(image.handle, Image::FORMAT, 1, 1, VkImageLayout::VK_IMAGE_LAYOUT_UNDEFINED, VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL);
        to_rendering.dst_access_mask = VkAccessFlags::VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT;
        unsafe { vk.vk_cmd_pipeline_barrier(commands, VkPipelineStageFlags::VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT, VkPipelineStageFlags::VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT, VkDependencyFlags::empty(), &[], &[], &[to_rendering]) };

        triangle.draw(&context, commands, image.view, image.size);

        // Le rendu doit être terminé avant que `read_pixels` copie l'image.
        let mut to_copy = VkImageMemoryBarrier::transition_layout(image.handle, Image::FORMAT, 1, 1, VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL, VkImageLayout::VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL);
        to_copy.src_access_mask = VkAccessFlags::VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT;
        to_copy.dst_access_mask = VkAccessFlags::VK_ACCESS_TRANSFER_READ_BIT;
        unsafe { vk.vk_cmd_pipeline_barrier(commands, VkPipelineStageFlags::VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT, VkPipelineStageFlags::VK_PIPELINE_STAGE_TRANSFER_BIT, VkDependencyFlags::empty(), &[], &[], &[to_copy]) };
    });

    let pixels = image.read_pixels(&context);
    let pixel = |x: usize, y: usize| pixels[y * image.size.width() as usize + x];
    let (orange, blue) = ([255, 51, 0, 255], [0, 0, 255, 255]);
    assert_eq!(pixel(32, 32), orange, "centre du triangle");
    assert_eq!(pixel(20, 20), orange, "coin haut gauche du triangle");
    assert_eq!(pixel(20, 44), blue, "à gauche de la pointe du bas");
    assert_eq!(pixel(0, 0), blue, "coin de l'image");
    assert_eq!(pixel(63, 63), blue, "coin de l'image");

    triangle.destroy(&context);
    image.destroy(&context);
}
