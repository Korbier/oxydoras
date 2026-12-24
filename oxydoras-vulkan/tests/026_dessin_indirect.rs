//! Exemple : dessiner deux triangles avec une seule commande. Leurs paramètres sont dans un buffer, que le GPU lit lui-même.
//!
//! Le même buffer pourrait contenir des milliers de dessins, ou être rempli par le GPU. La couleur passe par une push constant.

mod commun;

use commun::{ContexteToolkit, copier_image_vers_buffer};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkFormat, VkImageLayout, VkIndexType, VkVertexInputRate};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_draw_indexed_indirect_command::VkDrawIndexedIndirectCommand;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_flags::{VkBufferUsageFlags, VkCullModeFlags, VkImageAspectFlags, VkImageUsageFlags, VkShaderStageFlags};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_pipeline_color_blend_attachment_state::VkPipelineColorBlendAttachmentState;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_pipeline_vertex_input_state_create_info::{VkVertexInputAttributeDescription, VkVertexInputBindingDescription};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::{VkBufferImageCopy, VkExtent2D, VkExtent3D, VkImageSubresourceLayers, VkPushConstantRange};
use oxydoras_vulkan::binding::vk_vulkan_1_3::vk_rendering_attachment_info::VkRenderingAttachmentInfo;
use oxydoras_vulkan::errors::vk_error::VkError;
use oxydoras_vulkan::toolkit::buffer::Buffer;
use oxydoras_vulkan::toolkit::context::device::DeviceDescription;
use oxydoras_vulkan::toolkit::image::Image;
use oxydoras_vulkan::toolkit::shader_module::ShaderModule;
use oxydoras_vulkan::wrappers::{MemoryAccess, RawBufferDescription, RawImageDescription, RawPipeline, RawPipelineDescription, RawPipelineLayout, RawPipelineLayoutDescription};

const VERTEX_SHADER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/shaders/indirect.vert.spv");
const FRAGMENT_SHADER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/shaders/triangle.frag.spv");

const FORMAT: VkFormat = VkFormat::VK_FORMAT_R8G8B8A8_UNORM;
const COTE: u32 = 64;
const SOMMETS: [[f32; 2]; 3] = [[-0.3, -0.5], [0.3, -0.5], [0.0, 0.5]];
const INDICES: [u16; 3] = [0, 1, 2];
const ORANGE: [f32; 3] = [1.0, 0.2, 0.0];
const FOND: [f32; 4] = [0.0, 0.0, 1.0, 1.0];

#[test]
fn dessine_deux_triangles_en_une_commande() -> Result<(), VkError> {
    let contexte = ContexteToolkit::avec_options(&DeviceDescription { use_multi_draw_indirect: true, use_draw_indirect_first_instance: true, ..Default::default() })?;
    let device = &contexte.device;
    let taille = VkExtent2D::new(COTE, COTE);

    let sommets = creer_buffer(&contexte, VkBufferUsageFlags::VK_BUFFER_USAGE_VERTEX_BUFFER_BIT, &SOMMETS)?;
    let indices = creer_buffer(&contexte, VkBufferUsageFlags::VK_BUFFER_USAGE_INDEX_BUFFER_BIT, &INDICES)?;

    // Le même triangle, deux fois. `first_instance` dit au shader lequel il dessine.
    let dessin = |first_instance| VkDrawIndexedIndirectCommand { index_count: 3, instance_count: 1, first_index: 0, vertex_offset: 0, first_instance };
    let dessins = [dessin(0), dessin(1)];
    let parametres = creer_buffer(&contexte, VkBufferUsageFlags::VK_BUFFER_USAGE_INDIRECT_BUFFER_BIT, &dessins)?;

    let usage = VkImageUsageFlags::VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT | VkImageUsageFlags::VK_IMAGE_USAGE_TRANSFER_SRC_BIT;
    let image = Image::new(device, &RawImageDescription { format: FORMAT, extent: VkExtent3D::from(taille), usage, ..Default::default() }, MemoryAccess::Gpu)?;
    let mut lecture = Buffer::new(device, &RawBufferDescription::new(u64::from(COTE * COTE * 4), VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_DST_BIT), MemoryAccess::CpuRead)?;

    let plage = VkPushConstantRange { stage_flags: VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT, offset: 0, size: size_of_val(&ORANGE) as u32 };
    let layout = RawPipelineLayout::new(device.raw(), &RawPipelineLayoutDescription { set_layouts: &[], push_constant_ranges: &[plage] })?;
    let pipeline = creer_pipeline(&contexte, &layout, taille)?;

    contexte.executer(|commandes| {
        commandes.transition_image_layout(&image, VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL);
        commandes.begin_rendering(&taille, None, &[VkRenderingAttachmentInfo::color(image.raw_image_view()?.handle(), FOND)]);
        commandes.bind_graphic_pipeline(&pipeline);
        commandes.bind_vertex_buffers(0, &[(&sommets, 0)]);
        commandes.bind_index_buffer(&indices, 0, VkIndexType::VK_INDEX_TYPE_UINT16);
        commandes.push_constants(&layout, VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT, 0, &ORANGE);
        commandes.draw_indexed_indirect(&parametres, 0, dessins.len() as u32, size_of::<VkDrawIndexedIndirectCommand>() as u32);
        commandes.end_rendering();

        commandes.transition_image_layout(&image, VkImageLayout::VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL);
        let region = VkBufferImageCopy {
            image_subresource: VkImageSubresourceLayers { aspect_mask: VkImageAspectFlags::VK_IMAGE_ASPECT_COLOR_BIT, layer_count: 1, ..Default::default() },
            image_extent: VkExtent3D::from(taille),
            ..Default::default()
        };
        copier_image_vers_buffer(contexte.instance.vulkan(), &contexte.instance.handle(), &commandes.handle(), image.handle(), lecture.handle(), &region);
        Ok(())
    })?;

    lecture.map()?;
    let pixels = lecture.read()?.as_chunks::<4>().0.to_vec();
    let pixel = |x: usize, y: usize| pixels[y * COTE as usize + x];
    let (orange, bleu) = ([255, 51, 0, 255], [0, 0, 255, 255]);
    assert_eq!(pixel(16, 24), orange, "triangle de gauche");
    assert_eq!(pixel(48, 24), orange, "triangle de droite");
    assert_eq!(pixel(32, 24), bleu, "entre les deux");
    Ok(())
}

fn creer_buffer<T: Copy>(contexte: &ContexteToolkit, usage: VkBufferUsageFlags, valeurs: &[T]) -> Result<Buffer, VkError> {
    let mut buffer = Buffer::new(&contexte.device, &RawBufferDescription::new(size_of_val(valeurs) as u64, usage), MemoryAccess::CpuWrite)?;
    buffer.map()?;
    buffer.write(valeurs)?;
    Ok(buffer)
}

fn creer_pipeline(contexte: &ContexteToolkit, layout: &RawPipelineLayout, taille: VkExtent2D) -> Result<RawPipeline, VkError> {
    let vertex_shader = ShaderModule::new(&contexte.device, VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT, VERTEX_SHADER)?;
    let fragment_shader = ShaderModule::new(&contexte.device, VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT, FRAGMENT_SHADER)?;

    let description = RawPipelineDescription {
        extent: taille,
        shader_modules: &[vertex_shader.raw_shader_module(), fragment_shader.raw_shader_module()],
        vertex_input_binding_description: &[VkVertexInputBindingDescription {
            binding: 0,
            stride: size_of_val(&SOMMETS[0]) as u32,
            input_rate: VkVertexInputRate::VK_VERTEX_INPUT_RATE_VERTEX,
        }],
        vertex_input_attribute_description: &[VkVertexInputAttributeDescription::new(0, 0, VkFormat::VK_FORMAT_R32G32_SFLOAT, 0)],
        color_blend_attachment_states: &[VkPipelineColorBlendAttachmentState::default()],
        rendering_color_attachment_formats: &[FORMAT],
        rasterization_culling: VkCullModeFlags::empty(),
        ..Default::default()
    };
    RawPipeline::new(contexte.device.raw(), layout, &description)
}
