use std::mem::offset_of;
use std::path::Path;

use oxydoras_core::error::GameError;
use oxydoras_core::render::{RenderContext, RenderFrame, Renderer};
use oxydoras_vulkan::errors::vk_error::VkError;
use oxydoras_vulkan::toolkit::buffer::{Buffer, BufferDescription};
use oxydoras_vulkan::toolkit::context::device::Device;
use oxydoras_vulkan::toolkit::memory::MemoryAccess;
use oxydoras_vulkan::toolkit::pipeline::pipeline_layout::{PipelineLayout, PipelineLayoutDescription};
use oxydoras_vulkan::toolkit::pipeline::{Pipeline, PipelineDescription};
use oxydoras_vulkan::toolkit::vk::{VkBufferUsageFlags, VkFormat, VkImageLayout, VkIndexType, VkRenderingAttachmentInfo, VkShaderStageFlags, VkVertexInputAttributeDescription, VkVertexInputBindingDescription, VkVertexInputRate};

/// Même disposition que les entrées de `shaders/triangle.vert`.
#[repr(C)]
#[derive(Clone, Copy)]
struct Vertex {
    position: [f32; 2],
    color: [f32; 3],
}

const BACKGROUND: [f32; 4] = [0.02, 0.02, 0.05, 1.0];

// Dans Vulkan, y vaut -1 en haut et 1 en bas. Les sommets tournent dans le sens inverse des aiguilles d'une montre : c'est la face
// avant, et `Pipeline` ne dessine pas l'autre.
const VERTICES: [Vertex; 3] = [Vertex { position: [0.0, -0.5], color: [1.0, 0.0, 0.0] }, Vertex { position: [-0.5, 0.5], color: [0.0, 1.0, 0.0] }, Vertex { position: [0.5, 0.5], color: [0.0, 0.0, 1.0] }];
const INDICES: [u16; 3] = [0, 1, 2];

/// Lus au démarrage du programme, dans le dossier de l'exemple.
const SHADERS: [(&str, VkShaderStageFlags); 2] = [
    (concat!(env!("CARGO_MANIFEST_DIR"), "/examples/002_triangle_core/shaders/triangle.vert.spv"), VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT),
    (concat!(env!("CARGO_MANIFEST_DIR"), "/examples/002_triangle_core/shaders/triangle.frag.spv"), VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT),
];

/// Rien ne change d'une frame à l'autre : un seul exemplaire de chaque objet suffit.
pub struct TriangleRenderer {
    vertices: Buffer,
    indices: Buffer,
    pipeline: Pipeline,
}

impl TriangleRenderer {
    pub fn new(context: &RenderContext) -> Result<Self, VkError> {
        Ok(Self {
            vertices: create_buffer(context.device, VkBufferUsageFlags::VK_BUFFER_USAGE_VERTEX_BUFFER_BIT, &VERTICES)?,
            indices: create_buffer(context.device, VkBufferUsageFlags::VK_BUFFER_USAGE_INDEX_BUFFER_BIT, &INDICES)?,
            pipeline: create_pipeline(context.device, context.format)?,
        })
    }
}

impl Renderer for TriangleRenderer {
    fn render(&mut self, frame: &RenderFrame) -> Result<(), GameError> {
        let RenderFrame { commands, image, size, .. } = frame;

        commands.transition_image_layout(*image, VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL);
        commands.begin_rendering(size, None, &[VkRenderingAttachmentInfo::color(image.image_view_handle(), BACKGROUND)]);
        commands.bind_graphic_pipeline(&self.pipeline);
        commands.set_viewport_and_scissor(size);
        commands.bind_vertex_buffers(0, &[(&self.vertices, 0)]);
        commands.bind_index_buffer(&self.indices, 0, VkIndexType::VK_INDEX_TYPE_UINT16);
        commands.draw_indexed(INDICES.len() as u32, 1, 0, 0, 0);
        commands.end_rendering();
        Ok(())
    }
}

/// Un buffer que le CPU remplit directement. Pour de gros objets, mieux vaut une mémoire réservée au GPU et une copie.
fn create_buffer<T: Copy>(device: &Device, usage: VkBufferUsageFlags, content: &[T]) -> Result<Buffer, VkError> {
    let mut buffer = Buffer::new(device, &BufferDescription::new(size_of_val(content) as u64, usage), MemoryAccess::CpuWrite)?;
    buffer.map()?;
    buffer.write(content)?;
    Ok(buffer)
}

/// Le pipeline réunit les shaders et les réglages du dessin. `format` est celui des images du swapchain.
fn create_pipeline(device: &Device, format: VkFormat) -> Result<Pipeline, VkError> {
    // Ces shaders ne lisent ni buffer, ni texture, ni push constant.
    let layout = PipelineLayout::new(device, &PipelineLayoutDescription { set_layouts: &[], push_constant_ranges: &[] })?;

    let description = PipelineDescription {
        shaders: &SHADERS.map(|(path, stage)| (Path::new(path), stage)),
        // Comment lire un `Vertex` dans le vertex buffer.
        vertex_input_binding_description: &[VkVertexInputBindingDescription { binding: 0, stride: size_of::<Vertex>() as u32, input_rate: VkVertexInputRate::VK_VERTEX_INPUT_RATE_VERTEX }],
        vertex_input_attribute_description: &[
            VkVertexInputAttributeDescription::new(0, 0, VkFormat::VK_FORMAT_R32G32_SFLOAT, offset_of!(Vertex, position) as u32),
            VkVertexInputAttributeDescription::new(0, 1, VkFormat::VK_FORMAT_R32G32B32_SFLOAT, offset_of!(Vertex, color) as u32),
        ],
        rendering_color_attachment_formats: &[format],
        ..Default::default()
    };
    Pipeline::new(device, &layout, &description)
}
