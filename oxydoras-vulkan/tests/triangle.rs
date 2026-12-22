//! Exemple : dessiner un triangle sans fenêtre, puis vérifier ses pixels.
//!
//! Le dessin lui-même est dans `commun/triangle.rs`, partagé avec l'exemple `triangle`, qui ouvre une fenêtre.

mod commun;

use commun::{Contexte, Image, Triangle};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::VkImageLayout;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_flags::{VkAccessFlags, VkDependencyFlags, VkPipelineStageFlags};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_image_memory_barrier::VkImageMemoryBarrier;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::VkExtent2D;

#[test]
fn dessine_un_triangle() {
    let contexte = Contexte::new();
    let vk = contexte.vulkan.v1_0();

    let image = Image::new(&contexte, VkExtent2D::new(64, 64));
    let triangle = Triangle::new(&contexte, Image::FORMAT);

    contexte.executer(|commandes| {
        // Une image neuve n'a pas de disposition : la barrière la prépare pour le rendu.
        let mut vers_rendu = VkImageMemoryBarrier::transition_layout(
            image.handle,
            Image::FORMAT,
            1,
            1,
            VkImageLayout::VK_IMAGE_LAYOUT_UNDEFINED,
            VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL,
        );
        vers_rendu.dst_access_mask = VkAccessFlags::VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT;
        vk.vk_cmd_pipeline_barrier(
            commandes,
            VkPipelineStageFlags::VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT,
            VkPipelineStageFlags::VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT,
            VkDependencyFlags::empty(),
            &[],
            &[],
            &[vers_rendu],
        );

        triangle.dessiner(&contexte, commandes, image.view, image.taille);

        // Le rendu doit être terminé avant que `lire_pixels` copie l'image.
        let mut vers_copie = VkImageMemoryBarrier::transition_layout(
            image.handle,
            Image::FORMAT,
            1,
            1,
            VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL,
            VkImageLayout::VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL,
        );
        vers_copie.src_access_mask = VkAccessFlags::VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT;
        vers_copie.dst_access_mask = VkAccessFlags::VK_ACCESS_TRANSFER_READ_BIT;
        vk.vk_cmd_pipeline_barrier(
            commandes,
            VkPipelineStageFlags::VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT,
            VkPipelineStageFlags::VK_PIPELINE_STAGE_TRANSFER_BIT,
            VkDependencyFlags::empty(),
            &[],
            &[],
            &[vers_copie],
        );
    });

    let pixels = image.lire_pixels(&contexte);
    let pixel = |x: usize, y: usize| pixels[y * image.taille.width() as usize + x];
    let (orange, bleu) = ([255, 51, 0, 255], [0, 0, 255, 255]);
    assert_eq!(pixel(32, 32), orange, "centre du triangle");
    assert_eq!(pixel(20, 20), orange, "coin haut gauche du triangle");
    assert_eq!(pixel(20, 44), bleu, "à gauche de la pointe du bas");
    assert_eq!(pixel(0, 0), bleu, "coin de l'image");
    assert_eq!(pixel(63, 63), bleu, "coin de l'image");

    triangle.detruire(&contexte);
    image.detruire(&contexte);
}
