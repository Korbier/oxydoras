use std::mem::offset_of;
use std::path::Path;

use oxydoras_core::error::GameError;
use oxydoras_core::rendering::mesh::{Mesh, Vertex};
use oxydoras_core::rendering::{RenderContext, RenderFrame, Renderer};
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::buffer::{Buffer, BufferDescription};
use oxydoras_ext_vulkan::toolkit::context::device::Device;
use oxydoras_ext_vulkan::toolkit::memory::MemoryAccess;
use oxydoras_ext_vulkan::toolkit::pipeline::pipeline_layout::{PipelineLayout, PipelineLayoutDescription};
use oxydoras_ext_vulkan::toolkit::pipeline::{Pipeline, PipelineDescription};
use oxydoras_ext_vulkan::toolkit::vk::{VkBufferUsageFlags, VkFormat, VkImageLayout, VkIndexType, VkRenderingAttachmentInfo, VkShaderStageFlags, VkVertexInputAttributeDescription, VkVertexInputBindingDescription, VkVertexInputRate};

const BACKGROUND: [f32; 4] = [0.02, 0.02, 0.05, 1.0];

/// Lus au démarrage du programme, dans le dossier de l'exemple.
const SHADERS: [(&str, VkShaderStageFlags); 2] = [
    (concat!(env!("CARGO_MANIFEST_DIR"), "/examples/1002_triangle_core/shaders/triangle.vert.spv"), VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT),
    (concat!(env!("CARGO_MANIFEST_DIR"), "/examples/1002_triangle_core/shaders/triangle.frag.spv"), VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT),
];

/// Rien ne change d'une frame à l'autre : un seul exemplaire de chaque objet suffit.
pub struct TriangleRenderer {
    vertices: Buffer,
    indices: Buffer,
    index_count: u32,
    pipeline: Pipeline,
}

impl TriangleRenderer {
    pub fn new(context: &RenderContext) -> Result<Self, VkError> {
        let mesh = Mesh::triangle();
        Ok(Self {
            vertices: create_buffer(context.device, VkBufferUsageFlags::VK_BUFFER_USAGE_VERTEX_BUFFER_BIT, &mesh.vertices)?,
            indices: create_buffer(context.device, VkBufferUsageFlags::VK_BUFFER_USAGE_INDEX_BUFFER_BIT, &mesh.indices)?,
            index_count: mesh.indices.len() as u32,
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
        commands.bind_index_buffer(&self.indices, 0, VkIndexType::VK_INDEX_TYPE_UINT32);
        commands.draw_indexed(self.index_count, 1, 0, 0, 0);
        commands.end_rendering();
        Ok(())
    }
}

/// Un buffer que le CPU remplit directement. Pour de gros objets, mieux vaut une mémoire réservée au GPU et une copie.
fn create_buffer<T: Copy>(device: &Device, usage: VkBufferUsageFlags, content: &[T]) -> Result<Buffer, VkError> {
    let mut buffer = Buffer::new(device, &BufferDescription::new(size_of_val(content) as u64, usage), MemoryAccess::CpuWrite)?;
    buffer.map_and_write(content)?;
    Ok(buffer)
}

/// Le pipeline réunit les shaders et les réglages du dessin. `format` est celui des images du swapchain.
fn create_pipeline(device: &Device, format: VkFormat) -> Result<Pipeline, VkError> {
    // Ces shaders ne lisent ni buffer, ni texture, ni push constant.
    let layout = PipelineLayout::new(device, &PipelineLayoutDescription { set_layouts: &[], push_constant_ranges: &[] })?;

    let description = PipelineDescription {
        shaders: &SHADERS.map(|(path, stage)| (Path::new(path), stage)),
        // Comment lire un `Vertex` dans le vertex buffer. Le shader n'a besoin que de sa position.
        vertex_input_binding_description: &[VkVertexInputBindingDescription { binding: 0, stride: size_of::<Vertex>() as u32, input_rate: VkVertexInputRate::VK_VERTEX_INPUT_RATE_VERTEX }],
        vertex_input_attribute_description: &[VkVertexInputAttributeDescription::new(0, 0, VkFormat::VK_FORMAT_R32G32B32_SFLOAT, offset_of!(Vertex, position) as u32)],
        rendering_color_attachment_formats: &[format],
        ..Default::default()
    };
    Pipeline::new(device, &layout, &description)
}
