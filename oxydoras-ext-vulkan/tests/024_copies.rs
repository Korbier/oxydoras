//! Exemple : envoyer des données au GPU en plusieurs morceaux, comme le fera le streaming des ressources.
//!
//! Un seul buffer de transfert contient tous les morceaux. Une copie qui déborde est refusée avant d'atteindre Vulkan.

mod common;

use common::{ToolkitContext, copy_image_to_buffer};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkFormat, VkImageLayout};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_flags::{VkAccessFlags, VkBufferUsageFlags, VkImageAspectFlags, VkImageUsageFlags, VkPipelineStageFlags};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_types::{VkBufferCopy, VkBufferImageCopy, VkExtent3D, VkImageSubresourceLayers};
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::buffer::{Buffer, BufferDescription};
use oxydoras_ext_vulkan::toolkit::command::BufferImageRegion;
use oxydoras_ext_vulkan::toolkit::image::{Image, ImageDescription};
use oxydoras_ext_vulkan::toolkit::memory::MemoryAccess;

const COPY_DST: VkImageLayout = VkImageLayout::VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL;
const COPY: (VkPipelineStageFlags, VkAccessFlags) = (VkPipelineStageFlags::VK_PIPELINE_STAGE_TRANSFER_BIT, VkAccessFlags::VK_ACCESS_TRANSFER_WRITE_BIT);
const CPU: (VkPipelineStageFlags, VkAccessFlags) = (VkPipelineStageFlags::VK_PIPELINE_STAGE_HOST_BIT, VkAccessFlags::VK_ACCESS_HOST_READ_BIT);

/// Un buffer rempli par le CPU, que le GPU ne fait que lire.
fn staging_buffer(context: &ToolkitContext, bytes: &[u8]) -> Result<Buffer, VkError> {
    let mut buffer = Buffer::new(&context.device, &BufferDescription::new(bytes.len() as u64, VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_SRC_BIT), MemoryAccess::CpuWrite)?;
    buffer.map_and_write(bytes)?;
    Ok(buffer)
}

fn readback_buffer(context: &ToolkitContext, size: u64) -> Result<Buffer, VkError> {
    let mut buffer = Buffer::new(&context.device, &BufferDescription::new(size, VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_DST_BIT), MemoryAccess::CpuRead)?;
    buffer.map()?;
    Ok(buffer)
}

fn create_image(context: &ToolkitContext, format: VkFormat, side: u32, layers: u32, mip_levels: u32) -> Result<Image, VkError> {
    let usage = VkImageUsageFlags::VK_IMAGE_USAGE_TRANSFER_DST_BIT | VkImageUsageFlags::VK_IMAGE_USAGE_TRANSFER_SRC_BIT;
    Image::new(&context.device, &ImageDescription { format, extent: VkExtent3D::new(side, side, 1), usage, layers, mip_levels, ..Default::default() }, MemoryAccess::Gpu)
}

#[test]
fn fills_a_buffer_in_two_chunks() -> Result<(), VkError> {
    let context = ToolkitContext::new()?;
    let source = staging_buffer(&context, &[1, 2, 3, 4, 5, 6, 7, 8])?;
    let destination = readback_buffer(&context, 8)?;

    // Les deux moitiés, échangées.
    context.execute(|commands| {
        commands.transfer_buffer_to_buffer(&source, &destination, &VkBufferCopy { src_offset: 0, dst_offset: 4, size: 4 })?;
        commands.transfer_buffer_to_buffer(&source, &destination, &VkBufferCopy { src_offset: 4, dst_offset: 0, size: 4 })?;

        // Une seule barrière pour toutes les copies, qui ne se chevauchent pas.
        commands.buffer_barrier(&destination, COPY, CPU);

        let try_copy = |src_offset, dst_offset, size| commands.transfer_buffer_to_buffer(&source, &destination, &VkBufferCopy { src_offset, dst_offset, size });
        assert!(matches!(try_copy(0, 0, 9), Err(VkError::BufferCopyOutOfBounds { offset: 0, copy_size: 9, buffer_size: 8 })));
        assert!(matches!(try_copy(0, 5, 4), Err(VkError::BufferCopyOutOfBounds { offset: 5, .. })));
        assert!(matches!(try_copy(u64::MAX, 0, 4), Err(VkError::BufferCopyOutOfBounds { .. })), "l'addition ne doit pas déborder");
        try_copy(8, 8, 0) // une copie vide ne fait rien
    })?;

    assert_eq!(destination.read()?, [5, 6, 7, 8, 1, 2, 3, 4]);
    Ok(())
}

#[test]
fn fills_an_image_row_by_row() -> Result<(), VkError> {
    let context = ToolkitContext::new()?;

    // Deux couches de 4 x 4 pixels. Chaque ligne est un morceau du même buffer.
    let bytes: Vec<u8> = (0..128).collect();
    let source = staging_buffer(&context, &bytes)?;
    let image = create_image(&context, VkFormat::VK_FORMAT_R8G8B8A8_UNORM, 4, 2, 1)?;
    let destination = readback_buffer(&context, 128)?;

    context.execute(|commands| {
        assert!(matches!(commands.transfer_buffer_to_image(&source, &image), Err(VkError::ImageNotReadyForCopy { .. })), "il faut d'abord préparer l'image");

        commands.transition_image_layout(&image, COPY_DST);
        for row in 0..8 {
            commands.transfer_buffer_to_image_region(&source, &image, &BufferImageRegion { buffer_offset: u64::from(row) * 16, first_row: row % 4, row_count: 1, layer: row / 4, ..Default::default() })?;
        }
        commands.transition_image_layout(&image, VkImageLayout::VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL);

        let region = VkBufferImageCopy {
            image_subresource: VkImageSubresourceLayers { aspect_mask: VkImageAspectFlags::VK_IMAGE_ASPECT_COLOR_BIT, layer_count: 2, ..Default::default() },
            image_extent: VkExtent3D::new(4, 4, 1),
            ..Default::default()
        };
        copy_image_to_buffer(context.instance.raw().vulkan(), &context.instance.raw().handle(), &commands.handle(), image.handle(), destination.handle(), &region);
        Ok(())
    })?;

    assert_eq!(destination.read()?, bytes);
    Ok(())
}

#[test]
fn checks_the_size_against_the_format() -> Result<(), VkError> {
    let context = ToolkitContext::new()?;

    // Pour chaque format, la taille exacte de deux couches de 8 x 8 pixels.
    let formats = [
        (VkFormat::VK_FORMAT_R8_UNORM, 128),
        (VkFormat::VK_FORMAT_R8G8B8A8_SRGB, 512),
        (VkFormat::VK_FORMAT_R16G16B16A16_SFLOAT, 1024),
        (VkFormat::VK_FORMAT_D32_SFLOAT, 512),
        (VkFormat::VK_FORMAT_BC1_RGBA_UNORM_BLOCK, 64),
        (VkFormat::VK_FORMAT_BC7_UNORM_BLOCK, 128),
    ];
    for (format, size) in formats {
        let image = create_image(&context, format, 8, 2, 1)?;
        let (exact, too_small) = (staging_buffer(&context, &vec![0; size])?, staging_buffer(&context, &vec![0; size - 1])?);
        context.execute(|commands| {
            commands.transition_image_layout(&image, COPY_DST);
            assert!(matches!(commands.transfer_buffer_to_image(&too_small, &image), Err(VkError::BufferCopyOutOfBounds { .. })), "{}", format.name());
            commands.transfer_buffer_to_image(&exact, &image)
        })?;
    }

    Ok(())
}

#[test]
fn rejects_a_region_outside_the_image() -> Result<(), VkError> {
    let context = ToolkitContext::new()?;
    let source = staging_buffer(&context, &[0; 1024])?;
    let image = create_image(&context, VkFormat::VK_FORMAT_R8G8B8A8_UNORM, 8, 1, 4)?;
    let compressed = create_image(&context, VkFormat::VK_FORMAT_BC1_RGBA_UNORM_BLOCK, 8, 1, 4)?;

    context.execute(|commands| {
        commands.transition_image_layout(&image, COPY_DST);
        commands.transition_image_layout(&compressed, COPY_DST);
        let copy = |image, region| commands.transfer_buffer_to_image_region(&source, image, &region);
        let row = BufferImageRegion { row_count: 1, ..Default::default() };

        for region in [
            BufferImageRegion { row_count: 0, ..row },
            BufferImageRegion { first_row: 8, ..row },
            BufferImageRegion { first_row: u32::MAX, ..row },
            BufferImageRegion { mip_level: 4, ..row },
            BufferImageRegion { layer: 1, ..row },
            // Le deuxième niveau n'a plus que 4 lignes.
            BufferImageRegion { mip_level: 1, first_row: 4, ..row },
        ] {
            assert!(matches!(copy(&image, region), Err(VkError::ImageCopyOutOfBounds { .. })), "{region:?}");
        }
        assert!(matches!(copy(&image, BufferImageRegion { buffer_offset: 2, ..row }), Err(VkError::ImageCopyMisaligned { .. })));
        assert!(matches!(copy(&compressed, BufferImageRegion { first_row: 2, row_count: 4, ..row }), Err(VkError::ImageCopyMisaligned { .. })));

        // Les derniers niveaux d'une image compressée font 2 x 2 puis 1 x 1 pixels : moins qu'un bloc, mais un bloc entier dans le buffer.
        copy(&image, BufferImageRegion { mip_level: 3, ..row })?;
        copy(&compressed, BufferImageRegion { mip_level: 2, row_count: 2, ..row })?;
        copy(&compressed, BufferImageRegion { mip_level: 3, buffer_offset: 8, ..row })
    })?;
    Ok(())
}
