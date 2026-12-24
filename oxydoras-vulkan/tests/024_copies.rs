//! Exemple : envoyer des données au GPU en plusieurs morceaux, comme le fera le streaming des ressources.
//!
//! Un seul buffer de transfert contient tous les morceaux. Une copie qui déborde est refusée avant d'atteindre Vulkan.

mod commun;

use commun::{ContexteToolkit, copier_image_vers_buffer};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkFormat, VkImageLayout};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_flags::{VkAccessFlags, VkBufferUsageFlags, VkImageAspectFlags, VkImageUsageFlags, VkPipelineStageFlags};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::{VkBufferCopy, VkBufferImageCopy, VkExtent3D, VkImageSubresourceLayers};
use oxydoras_vulkan::errors::vk_error::VkError;
use oxydoras_vulkan::toolkit::buffer::Buffer;
use oxydoras_vulkan::toolkit::command::BufferImageRegion;
use oxydoras_vulkan::toolkit::image::Image;
use oxydoras_vulkan::wrappers::{MemoryAccess, RawBufferDescription, RawImageDescription};

const RECEVOIR: VkImageLayout = VkImageLayout::VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL;
const COPIE: (VkPipelineStageFlags, VkAccessFlags) = (VkPipelineStageFlags::VK_PIPELINE_STAGE_TRANSFER_BIT, VkAccessFlags::VK_ACCESS_TRANSFER_WRITE_BIT);
const CPU: (VkPipelineStageFlags, VkAccessFlags) = (VkPipelineStageFlags::VK_PIPELINE_STAGE_HOST_BIT, VkAccessFlags::VK_ACCESS_HOST_READ_BIT);

/// Un buffer rempli par le CPU, que le GPU ne fait que lire.
fn buffer_de_transfert(contexte: &ContexteToolkit, octets: &[u8]) -> Result<Buffer, VkError> {
    let mut buffer = Buffer::new(&contexte.device, &RawBufferDescription::new(octets.len() as u64, VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_SRC_BIT), MemoryAccess::CpuWrite)?;
    buffer.map()?;
    buffer.write(octets)?;
    Ok(buffer)
}

fn buffer_de_lecture(contexte: &ContexteToolkit, taille: u64) -> Result<Buffer, VkError> {
    let mut buffer = Buffer::new(&contexte.device, &RawBufferDescription::new(taille, VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_DST_BIT), MemoryAccess::CpuRead)?;
    buffer.map()?;
    Ok(buffer)
}

fn creer_image(contexte: &ContexteToolkit, format: VkFormat, cote: u32, layers: u32, mip_levels: u32) -> Result<Image, VkError> {
    let usage = VkImageUsageFlags::VK_IMAGE_USAGE_TRANSFER_DST_BIT | VkImageUsageFlags::VK_IMAGE_USAGE_TRANSFER_SRC_BIT;
    Image::new(&contexte.device, &RawImageDescription { format, extent: VkExtent3D::new(cote, cote, 1), usage, layers, mip_levels, ..Default::default() }, MemoryAccess::Gpu)
}

#[test]
fn remplit_un_buffer_en_deux_morceaux() -> Result<(), VkError> {
    let contexte = ContexteToolkit::new()?;
    let source = buffer_de_transfert(&contexte, &[1, 2, 3, 4, 5, 6, 7, 8])?;
    let destination = buffer_de_lecture(&contexte, 8)?;

    // Les deux moitiés, échangées.
    contexte.executer(|commandes| {
        commandes.transfer_buffer_to_buffer(&source, &destination, &VkBufferCopy { src_offset: 0, dst_offset: 4, size: 4 })?;
        commandes.transfer_buffer_to_buffer(&source, &destination, &VkBufferCopy { src_offset: 4, dst_offset: 0, size: 4 })?;

        // Une seule barrière pour toutes les copies, qui ne se chevauchent pas.
        commandes.buffer_barrier(&destination, COPIE, CPU);

        let deborde = |src_offset, dst_offset, size| commandes.transfer_buffer_to_buffer(&source, &destination, &VkBufferCopy { src_offset, dst_offset, size });
        assert!(matches!(deborde(0, 0, 9), Err(VkError::BufferCopyOutOfBounds { offset: 0, copy_size: 9, buffer_size: 8 })));
        assert!(matches!(deborde(0, 5, 4), Err(VkError::BufferCopyOutOfBounds { offset: 5, .. })));
        assert!(matches!(deborde(u64::MAX, 0, 4), Err(VkError::BufferCopyOutOfBounds { .. })), "l'addition ne doit pas déborder");
        deborde(8, 8, 0) // une copie vide ne fait rien
    })?;

    assert_eq!(destination.read()?, [5, 6, 7, 8, 1, 2, 3, 4]);
    Ok(())
}

#[test]
fn remplit_une_image_ligne_par_ligne() -> Result<(), VkError> {
    let contexte = ContexteToolkit::new()?;

    // Deux couches de 4 x 4 pixels. Chaque ligne est un morceau du même buffer.
    let octets: Vec<u8> = (0..128).collect();
    let source = buffer_de_transfert(&contexte, &octets)?;
    let image = creer_image(&contexte, VkFormat::VK_FORMAT_R8G8B8A8_UNORM, 4, 2, 1)?;
    let destination = buffer_de_lecture(&contexte, 128)?;

    contexte.executer(|commandes| {
        assert!(matches!(commandes.transfer_buffer_to_image(&source, &image), Err(VkError::ImageNotReadyForCopy { .. })), "il faut d'abord préparer l'image");

        commandes.transition_image_layout(&image, RECEVOIR);
        for ligne in 0..8 {
            commandes.transfer_buffer_to_image_region(
                &source,
                &image,
                &BufferImageRegion {
                    buffer_offset: u64::from(ligne) * 16,
                    first_row: ligne % 4,
                    row_count: 1,
                    layer: ligne / 4,
                    ..Default::default()
                },
            )?;
        }
        commandes.transition_image_layout(&image, VkImageLayout::VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL);

        let region = VkBufferImageCopy {
            image_subresource: VkImageSubresourceLayers { aspect_mask: VkImageAspectFlags::VK_IMAGE_ASPECT_COLOR_BIT, layer_count: 2, ..Default::default() },
            image_extent: VkExtent3D::new(4, 4, 1),
            ..Default::default()
        };
        copier_image_vers_buffer(contexte.instance.vulkan(), &contexte.instance.handle(), &commandes.handle(), image.handle(), destination.handle(), &region);
        Ok(())
    })?;

    assert_eq!(destination.read()?, octets);
    Ok(())
}

#[test]
fn verifie_la_taille_selon_le_format() -> Result<(), VkError> {
    let contexte = ContexteToolkit::new()?;

    // Pour chaque format, la taille exacte de deux couches de 8 x 8 pixels.
    let formats = [
        (VkFormat::VK_FORMAT_R8_UNORM, 128),
        (VkFormat::VK_FORMAT_R8G8B8A8_SRGB, 512),
        (VkFormat::VK_FORMAT_R16G16B16A16_SFLOAT, 1024),
        (VkFormat::VK_FORMAT_D32_SFLOAT, 512),
        (VkFormat::VK_FORMAT_BC1_RGBA_UNORM_BLOCK, 64),
        (VkFormat::VK_FORMAT_BC7_UNORM_BLOCK, 128),
    ];
    for (format, taille) in formats {
        let image = creer_image(&contexte, format, 8, 2, 1)?;
        let (juste, trop_petit) = (buffer_de_transfert(&contexte, &vec![0; taille])?, buffer_de_transfert(&contexte, &vec![0; taille - 1])?);
        contexte.executer(|commandes| {
            commandes.transition_image_layout(&image, RECEVOIR);
            assert!(matches!(commandes.transfer_buffer_to_image(&trop_petit, &image), Err(VkError::BufferCopyOutOfBounds { .. })), "{}", format.name());
            commandes.transfer_buffer_to_image(&juste, &image)
        })?;
    }

    Ok(())
}

#[test]
fn refuse_une_region_hors_de_l_image() -> Result<(), VkError> {
    let contexte = ContexteToolkit::new()?;
    let source = buffer_de_transfert(&contexte, &[0; 1024])?;
    let image = creer_image(&contexte, VkFormat::VK_FORMAT_R8G8B8A8_UNORM, 8, 1, 4)?;
    let compressee = creer_image(&contexte, VkFormat::VK_FORMAT_BC1_RGBA_UNORM_BLOCK, 8, 1, 4)?;

    contexte.executer(|commandes| {
        commandes.transition_image_layout(&image, RECEVOIR);
        commandes.transition_image_layout(&compressee, RECEVOIR);
        let copier = |image, region| commandes.transfer_buffer_to_image_region(&source, image, &region);
        let ligne = BufferImageRegion { row_count: 1, ..Default::default() };

        for region in [
            BufferImageRegion { row_count: 0, ..ligne },
            BufferImageRegion { first_row: 8, ..ligne },
            BufferImageRegion { first_row: u32::MAX, ..ligne },
            BufferImageRegion { mip_level: 4, ..ligne },
            BufferImageRegion { layer: 1, ..ligne },
            // Le deuxième niveau n'a plus que 4 lignes.
            BufferImageRegion { mip_level: 1, first_row: 4, ..ligne },
        ] {
            assert!(matches!(copier(&image, region), Err(VkError::ImageCopyOutOfBounds { .. })), "{region:?}");
        }
        assert!(matches!(copier(&image, BufferImageRegion { buffer_offset: 2, ..ligne }), Err(VkError::ImageCopyMisaligned { .. })));
        assert!(matches!(copier(&compressee, BufferImageRegion { first_row: 2, row_count: 4, ..ligne }), Err(VkError::ImageCopyMisaligned { .. })));

        // Les derniers niveaux d'une image compressée font 2 x 2 puis 1 x 1 pixels : moins qu'un bloc, mais un bloc entier dans le buffer.
        copier(&image, BufferImageRegion { mip_level: 3, ..ligne })?;
        copier(&compressee, BufferImageRegion { mip_level: 2, row_count: 2, ..ligne })?;
        copier(&compressee, BufferImageRegion { mip_level: 3, buffer_offset: 8, ..ligne })
    })?;
    Ok(())
}
