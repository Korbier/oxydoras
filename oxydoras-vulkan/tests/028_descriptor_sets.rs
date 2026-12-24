//! Exemple : donner des buffers et des textures aux shaders, avec les descriptor sets de toolkit.
//!
//! Le shader multiplie une teinte, lue dans un uniform buffer (binding 0), par la seconde texture d'un tableau (binding 2).

mod commun;

use std::path::Path;

use commun::{ContexteToolkit, copier_image_vers_buffer};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkDescriptorType, VkFormat, VkImageLayout, VkVertexInputRate};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_descriptor_set_layout_binding::VkDescriptorSetLayoutBinding;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_flags::{VkBufferUsageFlags, VkImageAspectFlags, VkImageUsageFlags, VkShaderStageFlags};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_pipeline_vertex_input_state_create_info::{VkVertexInputAttributeDescription, VkVertexInputBindingDescription};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::{VkBufferImageCopy, VkDescriptorPoolSize, VkExtent2D, VkExtent3D, VkImageSubresourceLayers, VkPushConstantRange};
use oxydoras_vulkan::binding::vk_vulkan_1_3::vk_rendering_attachment_info::VkRenderingAttachmentInfo;
use oxydoras_vulkan::errors::vk_error::VkError;
use oxydoras_vulkan::toolkit::buffer::Buffer;
use oxydoras_vulkan::toolkit::context::device::DeviceDescription;
use oxydoras_vulkan::toolkit::descriptor_set::DescriptorSet;
use oxydoras_vulkan::toolkit::descriptor_set::descriptor_pool::{DescriptorPool, DescriptorPoolDescription};
use oxydoras_vulkan::toolkit::descriptor_set::descriptor_set_layout::DescriptorSetLayout;
use oxydoras_vulkan::toolkit::descriptor_set::descriptor_set_linkable::{DescriptorResource, DescriptorSetLinkable};
use oxydoras_vulkan::toolkit::image::Image;
use oxydoras_vulkan::toolkit::pipeline::pipeline_layout::{PipelineLayout, PipelineLayoutDescription};
use oxydoras_vulkan::toolkit::pipeline::{Pipeline, PipelineDescription};
use oxydoras_vulkan::wrappers::{MemoryAccess, RawBufferDescription, RawImageDescription, RawSampler, RawSamplerDescription};

const VERTEX: VkShaderStageFlags = VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT;
const FRAGMENT: VkShaderStageFlags = VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT;
const SHADERS: [(&str, VkShaderStageFlags); 2] = [(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/shaders/profondeur.vert.spv"), VERTEX), (concat!(env!("CARGO_MANIFEST_DIR"), "/tests/shaders/texture.frag.spv"), FRAGMENT)];

const FORMAT: VkFormat = VkFormat::VK_FORMAT_R8G8B8A8_UNORM;
const COTE: u32 = 16;

/// Les numéros des bindings, dans le shader.
const TEINTE: u32 = 0;
const TEXTURES: u32 = 2;

const ROUGE: [f32; 4] = [1.0, 0.0, 0.0, 1.0];
const VERT: [f32; 4] = [0.0, 1.0, 0.0, 1.0];
const PIXEL_BLANC: [u8; 4] = [255; 4];
const PIXEL_JAUNE: [u8; 4] = [255, 255, 0, 255];
const PIXEL_BLEU: [u8; 4] = [0, 0, 255, 255];
const PIXEL_NOIR: [u8; 4] = [0, 0, 0, 255];
const PIXEL_ROUGE: [u8; 4] = [255, 0, 0, 255];
const PIXEL_VERT: [u8; 4] = [0, 255, 0, 255];

/// Un type du moteur, que toolkit ne connaît pas. `DescriptorSetLinkable` suffit pour le lier comme un buffer.
struct Texture {
    image: Image,
    sampler: RawSampler,
}

impl DescriptorSetLinkable for Texture {
    fn descriptor_resource(&self) -> Result<DescriptorResource<'_>, VkError> {
        DescriptorResource::texture(&self.image, &self.sampler)
    }
}

#[test]
fn le_shader_lit_un_buffer_et_une_texture() -> Result<(), VkError> {
    let contexte = ContexteToolkit::new()?;
    let layout = DescriptorSetLayout::new(&contexte.device, &bindings(VkDescriptorType::VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER))?;
    let rendu = Rendu::new(&contexte, &layout)?;
    let pool = DescriptorPool::new(&contexte.device, &DescriptorPoolDescription::default())?;

    let (rouge, vert) = (creer_uniform(&contexte, &[ROUGE])?, creer_uniform(&contexte, &[VERT])?);
    let (jaune, bleu) = (creer_texture(&contexte, PIXEL_JAUNE)?, creer_texture(&contexte, PIXEL_BLEU)?);

    // Un seul layout pour les deux sets.
    let premier = pool.allocate_descriptor_set(&layout)?;
    premier.link(TEINTE, &rouge)?;
    premier.link_array(TEXTURES, 0, &bleu)?;
    premier.link_array(TEXTURES, 1, &jaune)?;

    let second = pool.allocate_descriptor_set(&layout)?;
    second.link(TEINTE, &vert)?;
    second.link_array(TEXTURES, 0, &jaune)?;
    second.link_array(TEXTURES, 1, &bleu)?;

    // Les sets gardent en vie ce dont ils ont besoin.
    drop(pool);
    drop(layout);

    assert_eq!(rendu.dessiner(&premier, &[])?, PIXEL_ROUGE, "rouge x jaune");
    assert_eq!(rendu.dessiner(&second, &[])?, PIXEL_NOIR, "vert x bleu");

    // Le GPU a fini : le set peut changer.
    second.link_array(TEXTURES, 1, &jaune)?;
    assert_eq!(rendu.dessiner(&second, &[])?, PIXEL_VERT, "vert x jaune");
    Ok(())
}

/// Un seul buffer pour les paramètres de tous les objets, et un seul set : le décalage se donne au moment du dessin.
#[test]
fn un_decalage_dynamique_choisit_la_partie_du_buffer() -> Result<(), VkError> {
    let contexte = ContexteToolkit::new()?;
    let layout = DescriptorSetLayout::new(&contexte.device, &bindings(VkDescriptorType::VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER_DYNAMIC))?;
    let rendu = Rendu::new(&contexte, &layout)?;

    let tailles = [
        VkDescriptorPoolSize { descriptor_type: VkDescriptorType::VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER_DYNAMIC, descriptor_count: 1 },
        VkDescriptorPoolSize { descriptor_type: VkDescriptorType::VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER, descriptor_count: 2 },
    ];
    let pool = DescriptorPool::new(&contexte.device, &DescriptorPoolDescription { max_sets: 1, pool_sizes: &tailles, ..Default::default() })?;

    // 256 octets entre deux teintes : aucun GPU ne demande un alignement plus grand.
    let mut teintes = [[0.0; 4]; 17];
    (teintes[0], teintes[16]) = (ROUGE, VERT);
    let buffer = creer_uniform(&contexte, &teintes)?;
    let blanc = creer_texture(&contexte, PIXEL_BLANC)?;

    // Une seule teinte est visible à la fois, d'où la partie de buffer plutôt que le buffer entier.
    let set = pool.allocate_descriptor_set(&layout)?;
    set.link(TEINTE, &DescriptorResource::Buffer { buffer: &buffer, offset: 0, size: size_of_val(&ROUGE) as u64 })?;
    set.link_array(TEXTURES, 0, &blanc)?;
    set.link_array(TEXTURES, 1, &blanc)?;

    assert_eq!(rendu.dessiner(&set, &[0])?, PIXEL_ROUGE);
    assert_eq!(rendu.dessiner(&set, &[256])?, PIXEL_VERT);
    Ok(())
}

/// En bindless, une texture que le shader ne lit pas peut manquer, et le set peut changer après avoir été lié aux commandes.
#[test]
fn le_bindless_accepte_les_places_vides_et_les_changements() -> Result<(), VkError> {
    let contexte = ContexteToolkit::avec_options(&DeviceDescription { use_bindless_descriptor: true, ..Default::default() })?;
    let layout = DescriptorSetLayout::bindless(&contexte.device, &bindings(VkDescriptorType::VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER))?;
    let rendu = Rendu::new(&contexte, &layout)?;
    let pool = DescriptorPool::new(&contexte.device, &DescriptorPoolDescription { update_after_bind: true, ..Default::default() })?;

    let rouge = creer_uniform(&contexte, &[ROUGE])?;
    let (jaune, bleu) = (creer_texture(&contexte, PIXEL_JAUNE)?, creer_texture(&contexte, PIXEL_BLEU)?);

    let set = pool.allocate_descriptor_set(&layout)?;
    set.link(TEINTE, &rouge)?;
    set.link_array(TEXTURES, 1, &bleu)?; // rien à l'élément 0

    let pixel = rendu.dessiner_puis(&set, &[], || set.link_array(TEXTURES, 1, &jaune))?;
    assert_eq!(pixel, PIXEL_ROUGE, "la texture jaune a remplacé la bleue avant l'envoi");
    Ok(())
}

#[test]
fn refuse_un_lien_qui_ne_convient_pas() -> Result<(), VkError> {
    let contexte = ContexteToolkit::new()?;
    let layout = DescriptorSetLayout::new(&contexte.device, &bindings(VkDescriptorType::VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER))?;
    let pool = DescriptorPool::new(&contexte.device, &DescriptorPoolDescription::default())?;
    let set = pool.allocate_descriptor_set(&layout)?;
    let (rouge, bleu) = (creer_uniform(&contexte, &[ROUGE])?, creer_texture(&contexte, PIXEL_BLEU)?);

    // Le layout a deux bindings, mais leurs numéros sont 0 et 2.
    assert!(matches!(set.link(1, &rouge), Err(VkError::DescriptorSetBindingNotFound { binding: 1 })));
    assert!(matches!(set.link_array(TEXTURES, 2, &bleu), Err(VkError::DescriptorSetElementOutOfBounds { binding: TEXTURES, array_element: 2, descriptor_count: 2 })));
    assert!(matches!(set.link(TEXTURES, &rouge), Err(VkError::DescriptorSetTypeMismatch { binding: TEXTURES, .. })));
    let erreur = set.link(TEINTE, &bleu).unwrap_err();
    assert!(matches!(erreur, VkError::DescriptorSetTypeMismatch { binding: TEINTE, .. }));
    assert!(erreur.to_string().contains("VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER"), "{erreur}");

    // Une partie du buffer, qui fait 16 octets, doit y tenir et ne pas être vide.
    for (offset, size) in [(0, 17), (16, 1), (0, 0), (u64::MAX, 16)] {
        let partie = DescriptorResource::Buffer { buffer: &rouge, offset, size };
        let erreur = set.link(TEINTE, &partie).unwrap_err();
        assert!(matches!(erreur, VkError::DescriptorSetInvalidBufferRange { binding: TEINTE, buffer_size: 16, .. }), "{erreur}");
    }

    // Vulkan interdit de donner une vue à une image qui ne sert qu'à des copies.
    let copie = Texture {
        image: creer_image(&contexte, VkImageUsageFlags::VK_IMAGE_USAGE_TRANSFER_DST_BIT)?,
        sampler: RawSampler::new(contexte.device.raw(), &RawSamplerDescription::default())?,
    };
    assert!(matches!(set.link(TEXTURES, &copie), Err(VkError::ImageNoDefaultView)));
    Ok(())
}

#[test]
fn un_pool_se_reutilise_quand_ses_sets_sont_partis() -> Result<(), VkError> {
    let contexte = ContexteToolkit::new()?;
    let layout = DescriptorSetLayout::new(&contexte.device, &bindings(VkDescriptorType::VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER))?;
    let mut pool = DescriptorPool::new(&contexte.device, &DescriptorPoolDescription { max_sets: 1, ..Default::default() })?;

    let set = pool.allocate_descriptor_set(&layout)?;
    assert!(matches!(pool.reset(), Err(VkError::DescriptorPoolStillInUse)));

    // Le pool n'a qu'une place : sans `reset`, la suite demanderait un set de trop.
    drop(set);
    for _ in 0..3 {
        pool.reset()?;
        pool.allocate_descriptor_set(&layout)?;
    }
    Ok(())
}

fn bindings(type_de_teinte: VkDescriptorType) -> [VkDescriptorSetLayoutBinding<'static>; 2] {
    [VkDescriptorSetLayoutBinding::new(TEINTE, type_de_teinte, FRAGMENT), VkDescriptorSetLayoutBinding::new(TEXTURES, VkDescriptorType::VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER, FRAGMENT).descriptor_count(2)]
}

fn creer_uniform(contexte: &ContexteToolkit, teintes: &[[f32; 4]]) -> Result<Buffer, VkError> {
    let mut buffer = Buffer::new(&contexte.device, &RawBufferDescription::new(size_of_val(teintes) as u64, VkBufferUsageFlags::VK_BUFFER_USAGE_UNIFORM_BUFFER_BIT), MemoryAccess::CpuWrite)?;
    buffer.map()?;
    buffer.write(teintes)?;
    Ok(buffer)
}

fn creer_image(contexte: &ContexteToolkit, usage: VkImageUsageFlags) -> Result<Image, VkError> {
    Image::new(&contexte.device, &RawImageDescription { format: FORMAT, extent: VkExtent3D::from(VkExtent2D::new(COTE, COTE)), usage, ..Default::default() }, MemoryAccess::Gpu)
}

/// Une texture d'une seule couleur, prête à être lue par un shader.
fn creer_texture(contexte: &ContexteToolkit, couleur: [u8; 4]) -> Result<Texture, VkError> {
    let pixels = [couleur; (COTE * COTE) as usize];
    let mut source = Buffer::new(&contexte.device, &RawBufferDescription::new(size_of_val(&pixels) as u64, VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_SRC_BIT), MemoryAccess::CpuWrite)?;
    source.map()?;
    source.write(&pixels)?;

    let image = creer_image(contexte, VkImageUsageFlags::VK_IMAGE_USAGE_SAMPLED_BIT | VkImageUsageFlags::VK_IMAGE_USAGE_TRANSFER_DST_BIT)?;
    contexte.executer(|commandes| {
        commandes.transition_image_layout(&image, VkImageLayout::VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL);
        commandes.transfer_buffer_to_image(&source, &image)?;
        commandes.transition_image_layout(&image, VkImageLayout::VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL);
        Ok(())
    })?;
    Ok(Texture { image, sampler: RawSampler::new(contexte.device.raw(), &RawSamplerDescription::default())? })
}

/// De quoi dessiner un triangle avec un descriptor set.
struct Rendu<'a> {
    contexte: &'a ContexteToolkit,
    layout: PipelineLayout,
    pipeline: Pipeline,
    sommets: Buffer,
}

impl<'a> Rendu<'a> {
    fn new(contexte: &'a ContexteToolkit, set_layout: &DescriptorSetLayout) -> Result<Self, VkError> {
        // Le vertex shader est celui de `027_pipeline.rs`, qui attend une couleur et une profondeur.
        let plage = VkPushConstantRange { stage_flags: VERTEX, offset: 0, size: size_of::<[f32; 4]>() as u32 };
        let layout = PipelineLayout::new(&contexte.device, &PipelineLayoutDescription { set_layouts: &[set_layout], push_constant_ranges: &[plage] })?;

        let triangle: [[f32; 2]; 3] = [[-1.0, -1.0], [0.0, 1.0], [1.0, -1.0]];
        let description = PipelineDescription {
            shaders: &SHADERS.map(|(chemin, etape)| (Path::new(chemin), etape)),
            vertex_input_binding_description: &[VkVertexInputBindingDescription {
                binding: 0,
                stride: size_of_val(&triangle[0]) as u32,
                input_rate: VkVertexInputRate::VK_VERTEX_INPUT_RATE_VERTEX,
            }],
            vertex_input_attribute_description: &[VkVertexInputAttributeDescription::new(0, 0, VkFormat::VK_FORMAT_R32G32_SFLOAT, 0)],
            rendering_color_attachment_formats: &[FORMAT],
            ..Default::default()
        };
        let pipeline = Pipeline::new(&contexte.device, &layout, &description)?;

        let mut sommets = Buffer::new(&contexte.device, &RawBufferDescription::new(size_of_val(&triangle) as u64, VkBufferUsageFlags::VK_BUFFER_USAGE_VERTEX_BUFFER_BIT), MemoryAccess::CpuWrite)?;
        sommets.map()?;
        sommets.write(&triangle)?;
        Ok(Self { contexte, layout, pipeline, sommets })
    }

    /// Renvoie le pixel au centre de l'image.
    fn dessiner(&self, set: &DescriptorSet, decalages: &[u32]) -> Result<[u8; 4], VkError> {
        self.dessiner_puis(set, decalages, || Ok(()))
    }

    /// Appelle `avant_envoi` quand les commandes sont enregistrées, mais pas encore envoyées.
    fn dessiner_puis(&self, set: &DescriptorSet, decalages: &[u32], avant_envoi: impl FnOnce() -> Result<(), VkError>) -> Result<[u8; 4], VkError> {
        let taille = VkExtent2D::new(COTE, COTE);
        let image = creer_image(self.contexte, VkImageUsageFlags::VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT | VkImageUsageFlags::VK_IMAGE_USAGE_TRANSFER_SRC_BIT)?;
        let mut lecture = Buffer::new(&self.contexte.device, &RawBufferDescription::new(u64::from(COTE * COTE * 4), VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_DST_BIT), MemoryAccess::CpuRead)?;

        self.contexte.executer(|commandes| {
            commandes.transition_image_layout(&image, VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL);
            commandes.begin_rendering(&taille, None, &[VkRenderingAttachmentInfo::color(image.raw_image_view()?.handle(), [1.0; 4])]);
            commandes.set_viewport_and_scissor(&taille);
            commandes.bind_graphic_pipeline(&self.pipeline);
            commandes.bind_graphic_descriptor_sets(&self.layout, 0, &[set], decalages);
            commandes.bind_vertex_buffers(0, &[(&self.sommets, 0)]);
            commandes.push_constants(&self.layout, VERTEX, 0, &[0.0f32; 4]);
            commandes.draw(3, 1, 0, 0);
            commandes.end_rendering();

            commandes.transition_image_layout(&image, VkImageLayout::VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL);
            let region = VkBufferImageCopy {
                image_subresource: VkImageSubresourceLayers { aspect_mask: VkImageAspectFlags::VK_IMAGE_ASPECT_COLOR_BIT, layer_count: 1, ..Default::default() },
                image_extent: VkExtent3D::from(taille),
                ..Default::default()
            };
            copier_image_vers_buffer(self.contexte.instance.vulkan(), &self.contexte.instance.handle(), &commandes.handle(), image.handle(), lecture.handle(), &region);
            avant_envoi()
        })?;

        lecture.map()?;
        let centre = (COTE / 2 * COTE + COTE / 2) as usize;
        Ok(lecture.read()?.as_chunks::<4>().0[centre])
    }
}
