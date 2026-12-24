use crate::binding::vk_vulkan_1_0::vk_constants::{VkFormat, VkImageLayout};
use crate::binding::vk_vulkan_1_0::vk_types::{VkBufferImageCopy, VkDeviceSize, VkExtent3D, VkImageSubresourceLayers, VkOffset3D};
use crate::errors::vk_error::VkError;
use crate::toolkit::buffer::Buffer;
use crate::toolkit::image::Image;
use crate::toolkit::image_resource::ImageResource;

/// Des lignes entières d'une image, à copier depuis un buffer. De quoi remplir une image en plusieurs fois.
///
/// Dans le buffer, les lignes se suivent sans espace. Pour un format compressé par blocs (BC1 à BC7), `first_row` et `row_count`
/// sont des multiples de 4, sauf pour la fin de l'image.
#[derive(Debug, Default, Clone, Copy)]
pub struct BufferImageRegion {
    /// Où commencent les données dans le buffer, en octets. Un multiple de la taille d'un pixel, ou d'un bloc.
    pub buffer_offset: VkDeviceSize,

    pub first_row: u32,
    pub row_count: u32,
    pub mip_level: u32,

    /// Pour une cubemap, la face : de 0 à 5.
    pub layer: u32,
}

/// La région qui remplit le premier niveau de mipmap, toutes couches comprises.
pub(super) fn full_copy(from: &Buffer, to: &Image) -> Result<VkBufferImageCopy, VkError> {
    let region = BufferImageRegion { row_count: to.raw_image().extent().height(), ..Default::default() };
    checked_copy(from, to, &region, to.raw_image().layers())
}

/// La région demandée, ou une erreur si elle sort du buffer ou de l'image.
pub(super) fn region_copy(from: &Buffer, to: &Image, region: &BufferImageRegion) -> Result<VkBufferImageCopy, VkError> {
    checked_copy(from, to, region, 1)
}

fn checked_copy(from: &Buffer, to: &Image, region: &BufferImageRegion, layer_count: u32) -> Result<VkBufferImageCopy, VkError> {
    let image = to.raw_image();

    let layout = to.current_layout();
    if layout != VkImageLayout::VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL {
        return Err(VkError::ImageNotReadyForCopy { layout });
    }

    if region.mip_level >= image.mip_levels() {
        return Err(VkError::ImageCopyOutOfBounds { reason: "niveau de mipmap inexistant" });
    }
    if region.layer.checked_add(layer_count).is_none_or(|end| end > image.layers()) {
        return Err(VkError::ImageCopyOutOfBounds { reason: "couche inexistante" });
    }

    // Chaque niveau est deux fois plus petit que le précédent, sans descendre sous un pixel.
    let mip = |size: u32| (size >> region.mip_level).max(1);
    let (width, height, depth) = (mip(image.extent().width()), mip(image.extent().height()), mip(image.extent().depth()));
    let Some(end_row) = region.first_row.checked_add(region.row_count).filter(|end| region.row_count > 0 && *end <= height) else {
        return Err(VkError::ImageCopyOutOfBounds { reason: "lignes inexistantes" });
    };

    let (block_side, block_size) = block(image.format()).ok_or(VkError::ImageCopyFormatNotSupported { format: image.format() })?;
    if !region.first_row.is_multiple_of(block_side) || (!end_row.is_multiple_of(block_side) && end_row != height) {
        return Err(VkError::ImageCopyMisaligned { reason: "les lignes coupent un bloc compressé" });
    }
    let is_depth_or_stencil = image.format().has_depth_component() || image.format().has_stencil_component();
    if !region.buffer_offset.is_multiple_of(if is_depth_or_stencil { 4 } else { block_size }) {
        return Err(VkError::ImageCopyMisaligned { reason: "buffer_offset n'est pas un multiple de la taille d'un pixel ou d'un bloc" });
    }

    let blocks = u64::from(width.div_ceil(block_side)) * u64::from(region.row_count.div_ceil(block_side));
    from.check_copy(region.buffer_offset, blocks * block_size * u64::from(depth) * u64::from(layer_count))?;

    Ok(VkBufferImageCopy {
        buffer_offset: region.buffer_offset,
        // Zéro : les lignes se suivent sans espace.
        buffer_row_length: 0,
        buffer_image_height: 0,
        image_subresource: VkImageSubresourceLayers {
            aspect_mask: Image::default_view_aspect(image.format()),
            mip_level: region.mip_level,
            base_array_layer: region.layer,
            layer_count,
        },
        // Pas de débordement : Vulkan limite la hauteur d'une image bien en dessous de `i32::MAX`.
        image_offset: VkOffset3D::new(0, region.first_row as i32, 0),
        image_extent: VkExtent3D::new(width, region.row_count, depth),
    })
}

/// Le côté d'un bloc en pixels et sa taille en octets. Un format non compressé a des blocs d'un seul pixel.
///
/// `None` pour les formats absents des PC (ETC2, ASTC) et ceux de la vidéo. Pour un format qui a une profondeur et un stencil,
/// c'est la taille de la profondeur seule, car une copie ne porte que sur l'un des deux.
fn block(format: VkFormat) -> Option<(u32, u64)> {
    // Les valeurs de VkFormat, dans l'ordre de la spécification : https://docs.vulkan.org/spec/latest/chapters/formats.html
    let (side, size) = match format.0 {
        1 => (1, 1),                     // R4G4
        2..=8 => (1, 2),                 // R4G4B4A4 à A1R5G5B5
        9..=15 => (1, 1),                // R8
        16..=22 => (1, 2),               // R8G8
        23..=36 => (1, 3),               // R8G8B8, B8G8R8
        37..=69 => (1, 4),               // R8G8B8A8 à A2B10G10R10
        70..=76 => (1, 2),               // R16
        77..=83 => (1, 4),               // R16G16
        84..=90 => (1, 6),               // R16G16B16
        91..=97 => (1, 8),               // R16G16B16A16
        98..=100 => (1, 4),              // R32
        101..=103 => (1, 8),             // R32G32
        104..=106 => (1, 12),            // R32G32B32
        107..=109 => (1, 16),            // R32G32B32A32
        110..=112 => (1, 8),             // R64
        113..=115 => (1, 16),            // R64G64
        116..=118 => (1, 24),            // R64G64B64
        119..=121 => (1, 32),            // R64G64B64A64
        122..=123 => (1, 4),             // B10G11R11, E5B9G9R9
        124 | 128 => (1, 2),             // D16, D16_S8
        125 | 126 | 129 | 130 => (1, 4), // X8_D24, D32, D24_S8, D32_S8
        127 => (1, 1),                   // S8
        131..=134 => (4, 8),             // BC1
        135..=138 => (4, 16),            // BC2, BC3
        139..=140 => (4, 8),             // BC4
        141..=146 => (4, 16),            // BC5 à BC7
        _ => return None,
    };
    Some((side, size))
}
