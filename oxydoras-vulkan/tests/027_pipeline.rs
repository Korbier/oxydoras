//! Exemple : créer des pipelines avec toolkit, et voir ce que changent leurs réglages.
//!
//! Un pipeline fige la façon de dessiner. Un moteur en a donc plusieurs, ici un pour les objets opaques et un pour les objets
//! transparents, qui partagent le même layout.

mod commun;

use std::path::Path;

use commun::{ContexteToolkit, copier_image_vers_buffer};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkDescriptorType, VkFormat, VkImageLayout, VkVertexInputRate};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_descriptor_set_layout_binding::VkDescriptorSetLayoutBinding;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_flags::{VkBufferUsageFlags, VkCullModeFlags, VkImageAspectFlags, VkImageUsageFlags, VkShaderStageFlags};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_pipeline_color_blend_attachment_state::VkPipelineColorBlendAttachmentState;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_pipeline_vertex_input_state_create_info::{VkVertexInputAttributeDescription, VkVertexInputBindingDescription};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::{VkBufferImageCopy, VkExtent2D, VkExtent3D, VkImageSubresourceLayers, VkPushConstantRange};
use oxydoras_vulkan::binding::vk_vulkan_1_3::vk_rendering_attachment_info::VkRenderingAttachmentInfo;
use oxydoras_vulkan::errors::vk_error::VkError;
use oxydoras_vulkan::toolkit::buffer::Buffer;
use oxydoras_vulkan::toolkit::descriptor_set::descriptor_set_layout::DescriptorSetLayout;
use oxydoras_vulkan::toolkit::image::Image;
use oxydoras_vulkan::toolkit::pipeline::pipeline_layout::{PipelineLayout, PipelineLayoutDescription};
use oxydoras_vulkan::toolkit::pipeline::{Pipeline, PipelineDescription};
use oxydoras_vulkan::wrappers::{MemoryAccess, RawBufferDescription, RawImageDescription};

const VERTEX: VkShaderStageFlags = VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT;
const SHADERS: [(&str, VkShaderStageFlags); 2] =
    [(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/shaders/profondeur.vert.spv"), VERTEX), (concat!(env!("CARGO_MANIFEST_DIR"), "/tests/shaders/triangle.frag.spv"), VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT)];

const FORMAT: VkFormat = VkFormat::VK_FORMAT_R8G8B8A8_UNORM;
const FORMAT_PROFONDEUR: VkFormat = VkFormat::VK_FORMAT_D32_SFLOAT;
const COTE: u32 = 64;

const FOND: [f32; 4] = [0.0, 0.0, 1.0, 1.0];

/// Deux fois le même triangle, vu de face puis de dos : seul l'ordre des sommets change.
const SOMMETS: [[f32; 2]; 6] = [[-0.5, -0.5], [0.0, 0.5], [0.5, -0.5], [-0.5, -0.5], [0.5, -0.5], [0.0, 0.5]];
const FACE: u32 = 0;
const DOS: u32 = 3;

const ORANGE: [f32; 3] = [1.0, 0.2, 0.0];
const VERT: [f32; 3] = [0.0, 1.0, 0.0];
const PIXEL_ORANGE: [u8; 4] = [255, 51, 0, 255];
const PIXEL_VERT: [u8; 4] = [0, 255, 0, 255];
const PIXEL_FOND: [u8; 4] = [0, 0, 255, 255];

/// Un triangle à dessiner : son pipeline, son premier sommet, sa couleur et sa profondeur, de 0 (tout près) à 1 (au loin).
type Dessin<'a> = (&'a Pipeline, u32, [f32; 3], f32);

#[test]
fn le_plus_proche_cache_le_plus_lointain() -> Result<(), VkError> {
    let contexte = ContexteToolkit::new()?;
    let layout = creer_layout(&contexte, &[])?;
    let opaque = creer_pipeline(&contexte, &layout, &PipelineDescription::default())?;
    let sans_ecriture = creer_pipeline(&contexte, &layout, &PipelineDescription { depth_write_enable: false, ..Default::default() })?;

    let centre = dessiner(&contexte, &layout, &[(&opaque, FACE, ORANGE, 0.25), (&opaque, FACE, VERT, 0.75)])?;
    assert_eq!(centre, PIXEL_ORANGE, "le second triangle est derrière le premier");

    // Le premier triangle n'a pas laissé sa profondeur : rien n'arrête le second.
    let centre = dessiner(&contexte, &layout, &[(&sans_ecriture, FACE, ORANGE, 0.25), (&opaque, FACE, VERT, 0.75)])?;
    assert_eq!(centre, PIXEL_VERT, "le premier triangle ne cache rien");

    // Mais il respecte celle des autres.
    let centre = dessiner(&contexte, &layout, &[(&opaque, FACE, ORANGE, 0.25), (&sans_ecriture, FACE, VERT, 0.75)])?;
    assert_eq!(centre, PIXEL_ORANGE, "le second triangle est derrière le premier");
    Ok(())
}

#[test]
fn les_faces_arriere_ne_sont_pas_dessinees() -> Result<(), VkError> {
    let contexte = ContexteToolkit::new()?;
    let layout = creer_layout(&contexte, &[])?;

    let par_defaut = creer_pipeline(&contexte, &layout, &PipelineDescription::default())?;
    assert_eq!(dessiner(&contexte, &layout, &[(&par_defaut, FACE, ORANGE, 0.5)])?, PIXEL_ORANGE, "de face");
    assert_eq!(dessiner(&contexte, &layout, &[(&par_defaut, DOS, ORANGE, 0.5)])?, PIXEL_FOND, "de dos");

    let deux_faces = creer_pipeline(&contexte, &layout, &PipelineDescription { cull_mode: VkCullModeFlags::empty(), ..Default::default() })?;
    assert_eq!(dessiner(&contexte, &layout, &[(&deux_faces, DOS, ORANGE, 0.5)])?, PIXEL_ORANGE, "de dos, sans tri des faces");
    Ok(())
}

/// Les sets du layout sont ceux que les shaders pourront lire. Ceux de ce fichier n'en lisent aucun, ce qui est permis.
#[test]
fn un_layout_decrit_les_ressources_des_shaders() -> Result<(), VkError> {
    let contexte = ContexteToolkit::new()?;
    let binding = VkDescriptorSetLayoutBinding::default().binding(0).descriptor_type(VkDescriptorType::VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER).descriptor_count(1).stage_flags(VERTEX);
    let camera = DescriptorSetLayout::new(&contexte.device, &[binding])?;

    let layout = creer_layout(&contexte, &[&camera])?;
    let pipeline = creer_pipeline(&contexte, &layout, &PipelineDescription::default())?;
    assert_eq!(dessiner(&contexte, &layout, &[(&pipeline, FACE, ORANGE, 0.5)])?, PIXEL_ORANGE);
    Ok(())
}

#[test]
fn refuse_une_description_incoherente() -> Result<(), VkError> {
    let contexte = ContexteToolkit::new()?;
    let layout = creer_layout(&contexte, &[])?;

    // Deux états pour une seule image de couleur.
    let etats = [VkPipelineColorBlendAttachmentState::default(), VkPipelineColorBlendAttachmentState::with_blending()];
    let erreur = creer_pipeline(&contexte, &layout, &PipelineDescription { color_blend_attachment_states: &etats, ..Default::default() }).unwrap_err();
    assert!(matches!(erreur, VkError::PipelineBlendStatesMismatch { format_count: 1, blend_state_count: 2 }), "{erreur}");

    // Le premier shader est déjà créé quand le second manque : il est détruit, sinon les validation layers le signaleraient.
    let shaders = [(Path::new(SHADERS[0].0), SHADERS[0].1), (Path::new("absent.spv"), VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT)];
    let erreur = Pipeline::new(&contexte.device, &layout, &PipelineDescription { shaders: &shaders, ..Default::default() }).unwrap_err();
    assert!(matches!(&erreur, VkError::ShaderModuleFileError { path, .. } if path.ends_with("absent.spv")), "{erreur}");
    Ok(())
}

/// La couleur et la profondeur du triangle passent par une push constant de quatre nombres.
fn creer_layout(contexte: &ContexteToolkit, set_layouts: &[&DescriptorSetLayout]) -> Result<PipelineLayout, VkError> {
    let plage = VkPushConstantRange { stage_flags: VERTEX, offset: 0, size: size_of::<[f32; 4]>() as u32 };
    PipelineLayout::new(&contexte.device, &PipelineLayoutDescription { set_layouts, push_constant_ranges: &[plage] })
}

/// Complète `reglages` avec ce que tous les pipelines de ce fichier ont en commun.
fn creer_pipeline(contexte: &ContexteToolkit, layout: &PipelineLayout, reglages: &PipelineDescription) -> Result<Pipeline, VkError> {
    let description = PipelineDescription {
        shaders: &SHADERS.map(|(chemin, etape)| (Path::new(chemin), etape)),
        vertex_input_binding_description: &[VkVertexInputBindingDescription {
            binding: 0,
            stride: size_of_val(&SOMMETS[0]) as u32,
            input_rate: VkVertexInputRate::VK_VERTEX_INPUT_RATE_VERTEX,
        }],
        vertex_input_attribute_description: &[VkVertexInputAttributeDescription::new(0, 0, VkFormat::VK_FORMAT_R32G32_SFLOAT, 0)],
        rendering_color_attachment_formats: &[FORMAT],
        rendering_depth_attachment_format: FORMAT_PROFONDEUR,
        ..*reglages
    };
    Pipeline::new(&contexte.device, layout, &description)
}

/// Dessine les triangles dans l'ordre, et renvoie le pixel au centre de l'image.
fn dessiner(contexte: &ContexteToolkit, layout: &PipelineLayout, dessins: &[Dessin]) -> Result<[u8; 4], VkError> {
    let device = &contexte.device;
    let taille = VkExtent2D::new(COTE, COTE);

    let mut sommets = Buffer::new(device, &RawBufferDescription::new(size_of_val(&SOMMETS) as u64, VkBufferUsageFlags::VK_BUFFER_USAGE_VERTEX_BUFFER_BIT), MemoryAccess::CpuWrite)?;
    sommets.map()?;
    sommets.write(&SOMMETS)?;

    let creer_image = |format, usage| Image::new(device, &RawImageDescription { format, extent: VkExtent3D::from(taille), usage, ..Default::default() }, MemoryAccess::Gpu);
    let couleur = creer_image(FORMAT, VkImageUsageFlags::VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT | VkImageUsageFlags::VK_IMAGE_USAGE_TRANSFER_SRC_BIT)?;
    let profondeur = creer_image(FORMAT_PROFONDEUR, VkImageUsageFlags::VK_IMAGE_USAGE_DEPTH_STENCIL_ATTACHMENT_BIT)?;
    let mut lecture = Buffer::new(device, &RawBufferDescription::new(u64::from(COTE * COTE * 4), VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_DST_BIT), MemoryAccess::CpuRead)?;

    contexte.executer(|commandes| {
        commandes.transition_image_layout(&couleur, VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL);
        commandes.transition_image_layout(&profondeur, VkImageLayout::VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL);

        commandes.begin_rendering(&taille, Some(VkRenderingAttachmentInfo::depth(profondeur.raw_image_view()?.handle())), &[VkRenderingAttachmentInfo::color(couleur.raw_image_view()?.handle(), FOND)]);
        commandes.set_viewport_and_scissor(&taille);
        commandes.bind_vertex_buffers(0, &[(&sommets, 0)]);
        for (pipeline, premier_sommet, [r, v, b], profondeur) in dessins {
            commandes.bind_graphic_pipeline(pipeline);
            commandes.push_constants(layout, VERTEX, 0, &[*r, *v, *b, *profondeur]);
            commandes.draw(3, 1, *premier_sommet, 0);
        }
        commandes.end_rendering();

        commandes.transition_image_layout(&couleur, VkImageLayout::VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL);
        let region = VkBufferImageCopy {
            image_subresource: VkImageSubresourceLayers { aspect_mask: VkImageAspectFlags::VK_IMAGE_ASPECT_COLOR_BIT, layer_count: 1, ..Default::default() },
            image_extent: VkExtent3D::from(taille),
            ..Default::default()
        };
        copier_image_vers_buffer(contexte.instance.vulkan(), &contexte.instance.handle(), &commandes.handle(), couleur.handle(), lecture.handle(), &region);
        Ok(())
    })?;

    lecture.map()?;
    let centre = (COTE / 2 * COTE + COTE / 2) as usize;
    Ok(lecture.read()?.as_chunks::<4>().0[centre])
}
