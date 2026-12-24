//! Exemple : changer un vertex buffer entre deux frames sans attendre le GPU, comme le fera le streaming des ressources.
//!
//! Le GPU peut commencer un envoi avant d'avoir fini le précédent. Sans barrière avant la copie, la première frame pourrait donc
//! lire les sommets de la seconde.

mod commun;

use std::path::Path;

use commun::{ContexteToolkit, copier_image_vers_buffer};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkCommandBufferLevel, VkFormat, VkImageLayout, VkVertexInputRate};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_flags::{VkAccessFlags, VkBufferUsageFlags, VkCullModeFlags, VkImageAspectFlags, VkImageUsageFlags, VkPipelineStageFlags, VkShaderStageFlags};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_pipeline_vertex_input_state_create_info::{VkVertexInputAttributeDescription, VkVertexInputBindingDescription};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::{VkBufferCopy, VkBufferImageCopy, VkExtent2D, VkExtent3D, VkImageSubresourceLayers};
use oxydoras_vulkan::binding::vk_vulkan_1_3::vk_rendering_attachment_info::VkRenderingAttachmentInfo;
use oxydoras_vulkan::errors::vk_error::VkError;
use oxydoras_vulkan::toolkit::buffer::Buffer;
use oxydoras_vulkan::toolkit::command::command_buffer::CommandBuffer;
use oxydoras_vulkan::toolkit::command::command_pool::{CommandPool, CommandPoolDescription};
use oxydoras_vulkan::toolkit::context::queue::SubmitDescription;
use oxydoras_vulkan::toolkit::image::Image;
use oxydoras_vulkan::toolkit::pipeline::pipeline_layout::{PipelineLayout, PipelineLayoutDescription};
use oxydoras_vulkan::toolkit::pipeline::{Pipeline, PipelineDescription};
use oxydoras_vulkan::wrappers::{MemoryAccess, RawBufferDescription, RawImageDescription};

const COTE: u32 = 8;
const FORMAT: VkFormat = VkFormat::VK_FORMAT_R8G8B8A8_UNORM;

const SOMMETS: (VkPipelineStageFlags, VkAccessFlags) = (VkPipelineStageFlags::VK_PIPELINE_STAGE_VERTEX_INPUT_BIT, VkAccessFlags::VK_ACCESS_VERTEX_ATTRIBUTE_READ_BIT);
const COPIE: (VkPipelineStageFlags, VkAccessFlags) = (VkPipelineStageFlags::VK_PIPELINE_STAGE_TRANSFER_BIT, VkAccessFlags::VK_ACCESS_TRANSFER_WRITE_BIT);
const CPU: (VkPipelineStageFlags, VkAccessFlags) = (VkPipelineStageFlags::VK_PIPELINE_STAGE_HOST_BIT, VkAccessFlags::VK_ACCESS_HOST_READ_BIT);

/// Position (x, y) puis couleur (r, v, b).
type Sommet = [f32; 5];
const TAILLE_TRIANGLE: u64 = size_of::<[Sommet; 3]>() as u64;

/// Un triangle assez grand pour couvrir toute l'image.
fn triangle([r, v, b]: [f32; 3]) -> [Sommet; 3] {
    [[-1.0, -1.0, r, v, b], [3.0, -1.0, r, v, b], [-1.0, 3.0, r, v, b]]
}

/// Le seul test de ce fichier : il change l'environnement du programme.
#[test]
fn change_les_sommets_entre_deux_frames() -> Result<(), VkError> {
    // Demande aux validation layers de vérifier aussi les barrières, ce qu'elles ne font pas par défaut.
    // SAFETY: aucun autre test ne tourne dans ce programme, et Vulkan n'est pas encore chargé.
    unsafe { std::env::set_var("VK_LAYER_ENABLES", "VK_VALIDATION_FEATURE_ENABLE_SYNCHRONIZATION_VALIDATION_EXT") };
    let contexte = ContexteToolkit::new()?;
    let device = &contexte.device;

    // Les sommets des trois frames attendent dans un buffer rempli par le CPU. Le GPU les copie, l'un après l'autre, dans `sommets`.
    let couleurs = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let mut source = Buffer::new(device, &RawBufferDescription::new(3 * TAILLE_TRIANGLE, VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_SRC_BIT), MemoryAccess::CpuWrite)?;
    source.map()?;
    source.write(&couleurs.map(triangle))?;
    let usage = VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_DST_BIT | VkBufferUsageFlags::VK_BUFFER_USAGE_VERTEX_BUFFER_BIT;
    let sommets = Buffer::new(device, &RawBufferDescription::new(TAILLE_TRIANGLE, usage), MemoryAccess::Gpu)?;

    let pipeline = creer_pipeline(&contexte)?;
    let command_pool = CommandPool::new(device, &CommandPoolDescription::new(contexte.famille))?;
    let frames = (0..3).map(|_| Frame::new(&contexte, &command_pool)).collect::<Result<Vec<_>, _>>()?;

    // Aucune attente entre les envois : seules les barrières de `enregistrer` gardent les frames dans l'ordre.
    for (numero, frame) in frames.iter().enumerate() {
        frame.enregistrer(&pipeline, &source, numero as u64 * TAILLE_TRIANGLE, &sommets)?;
        device.graphic_queue().submit(&SubmitDescription { command_buffers: &[&frame.commandes], ..Default::default() }, None)?;
    }
    contexte.executer(|commandes| {
        frames.iter().for_each(|frame| frame.copier_pour_le_cpu(&contexte, commandes));
        Ok(())
    })?;

    // Chaque frame a gardé ses propres sommets.
    for (frame, [r, v, b]) in frames.iter().zip(couleurs) {
        let attendu = [r, v, b, 1.0].map(|valeur| (valeur * 255.0) as u8);
        assert!(frame.lecture.read()?.as_chunks::<4>().0.iter().all(|pixel| *pixel == attendu), "la frame devrait être toute en {attendu:?}");
    }
    Ok(())
}

/// Ce qui sert à une seule frame : ses commandes, son image, et le buffer où le CPU lira les pixels.
struct Frame {
    commandes: CommandBuffer,
    image: Image,
    lecture: Buffer,
}

impl Frame {
    fn new(contexte: &ContexteToolkit, command_pool: &CommandPool) -> Result<Self, VkError> {
        let description = RawImageDescription {
            format: FORMAT,
            extent: VkExtent3D::new(COTE, COTE, 1),
            usage: VkImageUsageFlags::VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT | VkImageUsageFlags::VK_IMAGE_USAGE_TRANSFER_SRC_BIT,
            ..Default::default()
        };
        let octets = u64::from(COTE * COTE * 4);
        let mut lecture = Buffer::new(&contexte.device, &RawBufferDescription::new(octets, VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_DST_BIT), MemoryAccess::CpuRead)?;
        lecture.map()?;

        Ok(Self {
            commandes: command_pool.allocate_command_buffer(VkCommandBufferLevel::VK_COMMAND_BUFFER_LEVEL_PRIMARY)?,
            image: Image::new(&contexte.device, &description, MemoryAccess::Gpu)?,
            lecture,
        })
    }

    fn enregistrer(&self, pipeline: &Pipeline, source: &Buffer, src_offset: u64, sommets: &Buffer) -> Result<(), VkError> {
        let (commandes, taille) = (&self.commandes, VkExtent2D::new(COTE, COTE));
        commandes.begin()?;

        // La frame précédente a fini de lire les sommets, on les remplace, puis cette frame peut les lire.
        commandes.buffer_barrier(sommets, SOMMETS, COPIE);
        commandes.transfer_buffer_to_buffer(source, sommets, &VkBufferCopy { src_offset: 0, dst_offset: 0, size: TAILLE_TRIANGLE })?;
        // Deux copies au même endroit : sans barrière entre elles, rien ne dit laquelle l'emporte.
        commandes.buffer_barrier(sommets, COPIE, COPIE);
        commandes.transfer_buffer_to_buffer(source, sommets, &VkBufferCopy { src_offset, dst_offset: 0, size: TAILLE_TRIANGLE })?;
        commandes.buffer_barrier(sommets, COPIE, SOMMETS);

        commandes.transition_image_layout(&self.image, VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL);
        commandes.begin_rendering(&taille, None, &[VkRenderingAttachmentInfo::color(self.image.raw_image_view()?.handle(), [0.0; 4])]);
        commandes.bind_graphic_pipeline(pipeline);
        commandes.set_viewport_and_scissor(&taille);
        commandes.bind_vertex_buffers(0, &[(sommets, 0)]);
        commandes.draw(3, 1, 0, 0);
        commandes.end_rendering();
        commandes.end()
    }

    /// Copie l'image dans `lecture`. À part, une fois toutes les frames envoyées : ses barrières les mettraient dans l'ordre à la
    /// place de celles qu'on veut montrer.
    fn copier_pour_le_cpu(&self, contexte: &ContexteToolkit, commandes: &CommandBuffer) {
        commandes.transition_image_layout(&self.image, VkImageLayout::VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL);
        let region = VkBufferImageCopy {
            image_subresource: VkImageSubresourceLayers { aspect_mask: VkImageAspectFlags::VK_IMAGE_ASPECT_COLOR_BIT, layer_count: 1, ..Default::default() },
            image_extent: VkExtent3D::new(COTE, COTE, 1),
            ..Default::default()
        };
        copier_image_vers_buffer(contexte.instance.vulkan(), &contexte.instance.handle(), &commandes.handle(), self.image.handle(), self.lecture.handle(), &region);
        commandes.buffer_barrier(&self.lecture, COPIE, CPU);
    }
}

fn creer_pipeline(contexte: &ContexteToolkit) -> Result<Pipeline, VkError> {
    let shaders = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/shaders");
    let layout = PipelineLayout::new(&contexte.device, &PipelineLayoutDescription::default())?;
    let description = PipelineDescription {
        shaders: &[(&shaders.join("triangle.vert.spv"), VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT), (&shaders.join("triangle.frag.spv"), VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT)],
        vertex_input_binding_description: &[VkVertexInputBindingDescription { binding: 0, stride: size_of::<Sommet>() as u32, input_rate: VkVertexInputRate::VK_VERTEX_INPUT_RATE_VERTEX }],
        vertex_input_attribute_description: &[VkVertexInputAttributeDescription::new(0, 0, VkFormat::VK_FORMAT_R32G32_SFLOAT, 0), VkVertexInputAttributeDescription::new(0, 1, VkFormat::VK_FORMAT_R32G32B32_SFLOAT, 8)],
        rendering_color_attachment_formats: &[FORMAT],
        cull_mode: VkCullModeFlags::empty(),
        ..Default::default()
    };
    Pipeline::new(&contexte.device, &layout, &description)
}
