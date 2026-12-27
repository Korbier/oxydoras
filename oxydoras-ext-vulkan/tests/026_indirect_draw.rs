//! Exemple : dessiner deux triangles avec une seule commande. Leurs paramètres sont dans un buffer, que le GPU lit lui-même.
//!
//! Le même buffer pourrait contenir des milliers de dessins, ou être rempli par le GPU. La couleur passe par une push constant.

mod common;

use std::path::Path;

use common::{ToolkitContext, copy_image_to_buffer};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkFormat, VkImageLayout, VkIndexType, VkVertexInputRate};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_draw_indexed_indirect_command::VkDrawIndexedIndirectCommand;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_flags::{VkBufferUsageFlags, VkCullModeFlags, VkImageAspectFlags, VkImageUsageFlags, VkShaderStageFlags};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_pipeline_vertex_input_state_create_info::{VkVertexInputAttributeDescription, VkVertexInputBindingDescription};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_types::{VkBufferImageCopy, VkExtent2D, VkExtent3D, VkImageSubresourceLayers, VkPushConstantRange};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_3::vk_rendering_attachment_info::VkRenderingAttachmentInfo;
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::buffer::{Buffer, BufferDescription};
use oxydoras_ext_vulkan::toolkit::context::device::DeviceDescription;
use oxydoras_ext_vulkan::toolkit::image::{Image, ImageDescription};
use oxydoras_ext_vulkan::toolkit::memory::MemoryAccess;
use oxydoras_ext_vulkan::toolkit::pipeline::pipeline_layout::{PipelineLayout, PipelineLayoutDescription};
use oxydoras_ext_vulkan::toolkit::pipeline::{Pipeline, PipelineDescription};

const VERTEX_SHADER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/shaders/indirect.vert.spv");
const FRAGMENT_SHADER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/shaders/triangle.frag.spv");

const FORMAT: VkFormat = VkFormat::VK_FORMAT_R8G8B8A8_UNORM;
const SIDE: u32 = 64;
const VERTICES: [[f32; 2]; 3] = [[-0.3, -0.5], [0.3, -0.5], [0.0, 0.5]];
const INDICES: [u16; 3] = [0, 1, 2];
const ORANGE: [f32; 3] = [1.0, 0.2, 0.0];
const BACKGROUND: [f32; 4] = [0.0, 0.0, 1.0, 1.0];

#[test]
fn draws_two_triangles_with_one_command() -> Result<(), VkError> {
    let context = ToolkitContext::with_options(&DeviceDescription { use_multi_draw_indirect: true, use_draw_indirect_first_instance: true, ..Default::default() })?;
    let device = &context.device;
    let size = VkExtent2D::new(SIDE, SIDE);

    let vertices = create_buffer(&context, VkBufferUsageFlags::VK_BUFFER_USAGE_VERTEX_BUFFER_BIT, &VERTICES)?;
    let indices = create_buffer(&context, VkBufferUsageFlags::VK_BUFFER_USAGE_INDEX_BUFFER_BIT, &INDICES)?;

    // Le même triangle, deux fois. `first_instance` dit au shader lequel il dessine.
    let draw = |first_instance| VkDrawIndexedIndirectCommand { index_count: 3, instance_count: 1, first_index: 0, vertex_offset: 0, first_instance };
    let draws = [draw(0), draw(1)];
    let parameters = create_buffer(&context, VkBufferUsageFlags::VK_BUFFER_USAGE_INDIRECT_BUFFER_BIT, &draws)?;

    let usage = VkImageUsageFlags::VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT | VkImageUsageFlags::VK_IMAGE_USAGE_TRANSFER_SRC_BIT;
    let image = Image::new(device, &ImageDescription { format: FORMAT, extent: VkExtent3D::from(size), usage, ..Default::default() }, MemoryAccess::Gpu)?;
    let mut readback = Buffer::new(device, &BufferDescription::new(u64::from(SIDE * SIDE * 4), VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_DST_BIT), MemoryAccess::CpuRead)?;

    let range = VkPushConstantRange { stage_flags: VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT, offset: 0, size: size_of_val(&ORANGE) as u32 };
    let layout = PipelineLayout::new(device, &PipelineLayoutDescription { set_layouts: &[], push_constant_ranges: &[range] })?;
    let pipeline = create_pipeline(&context, &layout)?;

    context.execute(|commands| {
        commands.transition_image_layout(&image, VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL);
        commands.begin_rendering(&size, None, &[VkRenderingAttachmentInfo::color(image.image_view()?.handle(), BACKGROUND)]);
        commands.bind_graphic_pipeline(&pipeline);
        commands.set_viewport_and_scissor(&size);
        commands.bind_vertex_buffers(0, &[(&vertices, 0)]);
        commands.bind_index_buffer(&indices, 0, VkIndexType::VK_INDEX_TYPE_UINT16);
        commands.push_constants(&layout, VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT, 0, &ORANGE);
        commands.draw_indexed_indirect(&parameters, 0, draws.len() as u32, size_of::<VkDrawIndexedIndirectCommand>() as u32);
        commands.end_rendering();

        commands.transition_image_layout(&image, VkImageLayout::VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL);
        let region = VkBufferImageCopy {
            image_subresource: VkImageSubresourceLayers { aspect_mask: VkImageAspectFlags::VK_IMAGE_ASPECT_COLOR_BIT, layer_count: 1, ..Default::default() },
            image_extent: VkExtent3D::from(size),
            ..Default::default()
        };
        copy_image_to_buffer(context.instance.raw().vulkan(), &context.instance.raw().handle(), &commands.handle(), image.handle(), readback.handle(), &region);
        Ok(())
    })?;

    readback.map()?;
    let pixels = readback.read()?.as_chunks::<4>().0.to_vec();
    let pixel = |x: usize, y: usize| pixels[y * SIDE as usize + x];
    let (orange, blue) = ([255, 51, 0, 255], [0, 0, 255, 255]);
    assert_eq!(pixel(16, 24), orange, "triangle de gauche");
    assert_eq!(pixel(48, 24), orange, "triangle de droite");
    assert_eq!(pixel(32, 24), blue, "entre les deux");
    Ok(())
}

fn create_buffer<T: Copy>(context: &ToolkitContext, usage: VkBufferUsageFlags, values: &[T]) -> Result<Buffer, VkError> {
    let mut buffer = Buffer::new(&context.device, &BufferDescription::new(size_of_val(values) as u64, usage), MemoryAccess::CpuWrite)?;
    buffer.map_and_write(values)?;
    Ok(buffer)
}

fn create_pipeline(context: &ToolkitContext, layout: &PipelineLayout) -> Result<Pipeline, VkError> {
    let description = PipelineDescription {
        shaders: &[(Path::new(VERTEX_SHADER), VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT), (Path::new(FRAGMENT_SHADER), VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT)],
        vertex_input_binding_description: &[VkVertexInputBindingDescription {
            binding: 0,
            stride: size_of_val(&VERTICES[0]) as u32,
            input_rate: VkVertexInputRate::VK_VERTEX_INPUT_RATE_VERTEX,
        }],
        vertex_input_attribute_description: &[VkVertexInputAttributeDescription::new(0, 0, VkFormat::VK_FORMAT_R32G32_SFLOAT, 0)],
        rendering_color_attachment_formats: &[FORMAT],
        cull_mode: VkCullModeFlags::empty(),
        ..Default::default()
    };
    Pipeline::new(&context.device, layout, &description)
}
