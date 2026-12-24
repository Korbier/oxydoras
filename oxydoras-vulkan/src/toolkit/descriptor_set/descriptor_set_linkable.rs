use crate::binding::vk_vulkan_1_0::vk_constants::{VkDescriptorType, VkImageLayout};
use crate::binding::vk_vulkan_1_0::vk_types::VkDeviceSize;
use crate::errors::vk_error::VkError;
use crate::toolkit::buffer::Buffer;
use crate::toolkit::image::Image;
use crate::wrappers::{RawImageView, RawSampler};

/// Ce qu'un shader peut lire à travers un [`DescriptorSet`](crate::toolkit::descriptor_set::DescriptorSet).
///
/// Des références plutôt que des handles : la ressource existe donc encore au moment du lien.
#[derive(Debug, Clone, Copy)]
pub enum DescriptorResource<'a> {
    /// Une partie d'un buffer, en octets : ni vide, ni hors du buffer. Pour un uniform buffer, `offset` est un multiple de
    /// `min_uniform_buffer_offset_alignment`, dans les limites du GPU (256 convient partout).
    Buffer { buffer: &'a Buffer, offset: VkDeviceSize, size: VkDeviceSize },

    /// Une image et la façon de la lire. `image_layout` est sa disposition au moment du dessin, pas du lien.
    Texture { image_view: &'a RawImageView, sampler: &'a RawSampler, image_layout: VkImageLayout },
}

impl<'a> DescriptorResource<'a> {
    /// L'image entière, qui devra être en `SHADER_READ_ONLY_OPTIMAL` au moment du dessin.
    ///
    /// Renvoie `VkError::ImageNoDefaultView` si l'image ne sert qu'à des copies.
    pub fn texture(image: &'a Image, sampler: &'a RawSampler) -> Result<Self, VkError> {
        Ok(Self::Texture {
            image_view: image.raw_image_view()?,
            sampler,
            image_layout: VkImageLayout::VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL,
        })
    }

    /// Un binding de ce type peut-il recevoir cette ressource ?
    pub(super) fn fits(&self, descriptor_type: VkDescriptorType) -> bool {
        match self {
            Self::Buffer { .. } => matches!(
                descriptor_type,
                VkDescriptorType::VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER
                    | VkDescriptorType::VK_DESCRIPTOR_TYPE_STORAGE_BUFFER
                    | VkDescriptorType::VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER_DYNAMIC
                    | VkDescriptorType::VK_DESCRIPTOR_TYPE_STORAGE_BUFFER_DYNAMIC
            ),
            Self::Texture { .. } => {
                matches!(descriptor_type, VkDescriptorType::VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER | VkDescriptorType::VK_DESCRIPTOR_TYPE_SAMPLED_IMAGE | VkDescriptorType::VK_DESCRIPTOR_TYPE_SAMPLER)
            }
        }
    }
}

/// Ce qui peut être donné à `DescriptorSet::link`.
///
/// À implémenter pour les types du moteur, par exemple une texture qui réunit une `Image` et un `RawSampler` : elle se lie
/// alors comme un buffer, sans que toolkit la connaisse.
pub trait DescriptorSetLinkable {
    fn descriptor_resource(&self) -> Result<DescriptorResource<'_>, VkError>;
}

/// Le buffer entier.
///
/// Sur un binding de type `..._DYNAMIC`, il ne reste alors aucune place pour un décalage : tout décalage non nul sortirait du
/// buffer. Lier la taille d'un seul élément, avec `DescriptorResource::Buffer`.
impl DescriptorSetLinkable for Buffer {
    fn descriptor_resource(&self) -> Result<DescriptorResource<'_>, VkError> {
        Ok(DescriptorResource::Buffer { buffer: self, offset: 0, size: self.raw_buffer().size() })
    }
}

/// Pour lier une ressource sans créer de type, comme une partie d'un buffer.
impl DescriptorSetLinkable for DescriptorResource<'_> {
    fn descriptor_resource(&self) -> Result<DescriptorResource<'_>, VkError> {
        Ok(*self)
    }
}
