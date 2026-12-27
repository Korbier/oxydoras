//! Exemple : changer un vertex buffer entre deux frames sans attendre le GPU, comme le fera le streaming des ressources.
//!
//! Le GPU peut commencer un envoi avant d'avoir fini le précédent. Sans barrière avant la copie, la première frame pourrait donc
//! lire les sommets de la seconde.

mod common;

use std::path::Path;

use common::{ToolkitContext, copy_image_to_buffer};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkCommandBufferLevel, VkFormat, VkImageLayout, VkVertexInputRate};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_flags::{VkAccessFlags, VkBufferUsageFlags, VkCullModeFlags, VkImageAspectFlags, VkImageUsageFlags, VkPipelineStageFlags, VkShaderStageFlags};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_pipeline_vertex_input_state_create_info::{VkVertexInputAttributeDescription, VkVertexInputBindingDescription};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_types::{VkBufferCopy, VkBufferImageCopy, VkExtent2D, VkExtent3D, VkImageSubresourceLayers};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_3::vk_rendering_attachment_info::VkRenderingAttachmentInfo;
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::buffer::{Buffer, BufferDescription};
use oxydoras_ext_vulkan::toolkit::command::command_buffer::CommandBuffer;
use oxydoras_ext_vulkan::toolkit::command::command_pool::{CommandPool, CommandPoolDescription};
use oxydoras_ext_vulkan::toolkit::context::queue::SubmitDescription;
use oxydoras_ext_vulkan::toolkit::image::{Image, ImageDescription};
use oxydoras_ext_vulkan::toolkit::memory::MemoryAccess;
use oxydoras_ext_vulkan::toolkit::pipeline::pipeline_layout::{PipelineLayout, PipelineLayoutDescription};
use oxydoras_ext_vulkan::toolkit::pipeline::{Pipeline, PipelineDescription};

const SIDE: u32 = 8;
const FORMAT: VkFormat = VkFormat::VK_FORMAT_R8G8B8A8_UNORM;

const VERTEX_READ: (VkPipelineStageFlags, VkAccessFlags) = (VkPipelineStageFlags::VK_PIPELINE_STAGE_VERTEX_INPUT_BIT, VkAccessFlags::VK_ACCESS_VERTEX_ATTRIBUTE_READ_BIT);
const COPY: (VkPipelineStageFlags, VkAccessFlags) = (VkPipelineStageFlags::VK_PIPELINE_STAGE_TRANSFER_BIT, VkAccessFlags::VK_ACCESS_TRANSFER_WRITE_BIT);
const CPU: (VkPipelineStageFlags, VkAccessFlags) = (VkPipelineStageFlags::VK_PIPELINE_STAGE_HOST_BIT, VkAccessFlags::VK_ACCESS_HOST_READ_BIT);

/// Position (x, y) puis couleur (r, v, b).
type Vertex = [f32; 5];
const TRIANGLE_SIZE: u64 = size_of::<[Vertex; 3]>() as u64;

/// Un triangle assez grand pour couvrir toute l'image.
fn triangle([r, g, b]: [f32; 3]) -> [Vertex; 3] {
    [[-1.0, -1.0, r, g, b], [3.0, -1.0, r, g, b], [-1.0, 3.0, r, g, b]]
}

/// Le seul test de ce fichier : il change l'environnement du programme.
#[test]
fn changes_the_vertices_between_two_frames() -> Result<(), VkError> {
    // Demande aux validation layers de vérifier aussi les barrières, ce qu'elles ne font pas par défaut.
    // SAFETY: aucun autre test ne tourne dans ce programme, et Vulkan n'est pas encore chargé.
    unsafe { std::env::set_var("VK_LAYER_ENABLES", "VK_VALIDATION_FEATURE_ENABLE_SYNCHRONIZATION_VALIDATION_EXT") };
    let context = ToolkitContext::new()?;
    let device = &context.device;

    // Les sommets des trois frames attendent dans un buffer rempli par le CPU. Le GPU les copie, l'un après l'autre, dans `vertices`.
    let colors = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let mut source = Buffer::new(device, &BufferDescription::new(3 * TRIANGLE_SIZE, VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_SRC_BIT), MemoryAccess::CpuWrite)?;
    source.map_and_write(&colors.map(triangle))?;
    let usage = VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_DST_BIT | VkBufferUsageFlags::VK_BUFFER_USAGE_VERTEX_BUFFER_BIT;
    let vertices = Buffer::new(device, &BufferDescription::new(TRIANGLE_SIZE, usage), MemoryAccess::Gpu)?;

    let pipeline = create_pipeline(&context)?;
    let command_pool = CommandPool::new(device, &CommandPoolDescription::new(context.family))?;
    let frames = (0..3).map(|_| Frame::new(&context, &command_pool)).collect::<Result<Vec<_>, _>>()?;

    // Aucune attente entre les envois : seules les barrières de `record` gardent les frames dans l'ordre.
    for (frame_number, frame) in frames.iter().enumerate() {
        frame.record(&pipeline, &source, frame_number as u64 * TRIANGLE_SIZE, &vertices)?;
        device.graphic_queue().submit(&SubmitDescription { command_buffers: &[&frame.commands], ..Default::default() }, None)?;
    }
    context.execute(|commands| {
        frames.iter().for_each(|frame| frame.copy_for_cpu(&context, commands));
        Ok(())
    })?;

    // Chaque frame a gardé ses propres sommets.
    for (frame, [r, g, b]) in frames.iter().zip(colors) {
        let expected = [r, g, b, 1.0].map(|value| (value * 255.0) as u8);
        assert!(frame.readback.read()?.as_chunks::<4>().0.iter().all(|pixel| *pixel == expected), "la frame devrait être toute en {expected:?}");
    }
    Ok(())
}

/// Ce qui sert à une seule frame : ses commandes, son image, et le buffer où le CPU lira les pixels.
struct Frame {
    commands: CommandBuffer,
    image: Image,
    readback: Buffer,
}

impl Frame {
    fn new(context: &ToolkitContext, command_pool: &CommandPool) -> Result<Self, VkError> {
        let description = ImageDescription {
            format: FORMAT,
            extent: VkExtent3D::new(SIDE, SIDE, 1),
            usage: VkImageUsageFlags::VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT | VkImageUsageFlags::VK_IMAGE_USAGE_TRANSFER_SRC_BIT,
            ..Default::default()
        };
        let byte_count = u64::from(SIDE * SIDE * 4);
        let mut readback = Buffer::new(&context.device, &BufferDescription::new(byte_count, VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_DST_BIT), MemoryAccess::CpuRead)?;
        readback.map()?;

        Ok(Self {
            commands: command_pool.allocate_command_buffer(VkCommandBufferLevel::VK_COMMAND_BUFFER_LEVEL_PRIMARY)?,
            image: Image::new(&context.device, &description, MemoryAccess::Gpu)?,
            readback,
        })
    }

    fn record(&self, pipeline: &Pipeline, source: &Buffer, src_offset: u64, vertices: &Buffer) -> Result<(), VkError> {
        let (commands, size) = (&self.commands, VkExtent2D::new(SIDE, SIDE));
        commands.begin()?;

        // La frame précédente a fini de lire les sommets, on les remplace, puis cette frame peut les lire.
        commands.buffer_barrier(vertices, VERTEX_READ, COPY);
        commands.transfer_buffer_to_buffer(source, vertices, &VkBufferCopy { src_offset: 0, dst_offset: 0, size: TRIANGLE_SIZE })?;
        // Deux copies au même endroit : sans barrière entre elles, rien ne dit laquelle l'emporte.
        commands.buffer_barrier(vertices, COPY, COPY);
        commands.transfer_buffer_to_buffer(source, vertices, &VkBufferCopy { src_offset, dst_offset: 0, size: TRIANGLE_SIZE })?;
        commands.buffer_barrier(vertices, COPY, VERTEX_READ);

        commands.transition_image_layout(&self.image, VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL);
        commands.begin_rendering(&size, None, &[VkRenderingAttachmentInfo::color(self.image.image_view()?.handle(), [0.0; 4])]);
        commands.bind_graphic_pipeline(pipeline);
        commands.set_viewport_and_scissor(&size);
        commands.bind_vertex_buffers(0, &[(vertices, 0)]);
        commands.draw(3, 1, 0, 0);
        commands.end_rendering();
        commands.end()
    }

    /// Copie l'image dans `readback`. À part, une fois toutes les frames envoyées : ses barrières les mettraient dans l'ordre à la
    /// place de celles qu'on veut montrer.
    fn copy_for_cpu(&self, context: &ToolkitContext, commands: &CommandBuffer) {
        commands.transition_image_layout(&self.image, VkImageLayout::VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL);
        let region = VkBufferImageCopy {
            image_subresource: VkImageSubresourceLayers { aspect_mask: VkImageAspectFlags::VK_IMAGE_ASPECT_COLOR_BIT, layer_count: 1, ..Default::default() },
            image_extent: VkExtent3D::new(SIDE, SIDE, 1),
            ..Default::default()
        };
        copy_image_to_buffer(context.instance.raw().vulkan(), &context.instance.raw().handle(), &commands.handle(), self.image.handle(), self.readback.handle(), &region);
        commands.buffer_barrier(&self.readback, COPY, CPU);
    }
}

fn create_pipeline(context: &ToolkitContext) -> Result<Pipeline, VkError> {
    let shaders = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/shaders");
    let layout = PipelineLayout::new(&context.device, &PipelineLayoutDescription::default())?;
    let description = PipelineDescription {
        shaders: &[(&shaders.join("triangle.vert.spv"), VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT), (&shaders.join("triangle.frag.spv"), VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT)],
        vertex_input_binding_description: &[VkVertexInputBindingDescription { binding: 0, stride: size_of::<Vertex>() as u32, input_rate: VkVertexInputRate::VK_VERTEX_INPUT_RATE_VERTEX }],
        vertex_input_attribute_description: &[VkVertexInputAttributeDescription::new(0, 0, VkFormat::VK_FORMAT_R32G32_SFLOAT, 0), VkVertexInputAttributeDescription::new(0, 1, VkFormat::VK_FORMAT_R32G32B32_SFLOAT, 8)],
        rendering_color_attachment_formats: &[FORMAT],
        cull_mode: VkCullModeFlags::empty(),
        ..Default::default()
    };
    Pipeline::new(&context.device, &layout, &description)
}
