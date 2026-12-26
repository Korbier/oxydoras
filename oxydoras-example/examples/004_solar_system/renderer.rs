use std::mem::offset_of;
use std::path::Path;

use bytemuck::NoUninit;
use oxydoras_core::error::GameError;
use oxydoras_core::glam::{Mat4, Vec4};
use oxydoras_core::mesh::{Mesh, Shape, Vertex};
use oxydoras_core::render::{RenderContext, RenderFrame, Renderer};
use oxydoras_vulkan::errors::vk_error::VkError;
use oxydoras_vulkan::toolkit::buffer::{Buffer, BufferDescription};
use oxydoras_vulkan::toolkit::context::device::Device;
use oxydoras_vulkan::toolkit::descriptor_set::DescriptorSet;
use oxydoras_vulkan::toolkit::descriptor_set::descriptor_pool::{DescriptorPool, DescriptorPoolDescription};
use oxydoras_vulkan::toolkit::descriptor_set::descriptor_set_layout::DescriptorSetLayout;
use oxydoras_vulkan::toolkit::memory::MemoryAccess;
use oxydoras_vulkan::toolkit::pipeline::pipeline_layout::{PipelineLayout, PipelineLayoutDescription};
use oxydoras_vulkan::toolkit::pipeline::{Pipeline, PipelineDescription};
use oxydoras_vulkan::toolkit::vk::{
    VkBufferUsageFlags, VkDescriptorSetLayoutBinding, VkDescriptorType, VkFormat, VkImageLayout, VkIndexType, VkRenderingAttachmentInfo, VkShaderStageFlags, VkVertexInputAttributeDescription, VkVertexInputBindingDescription,
    VkVertexInputRate,
};

/// Un objet, tel que le shader le lit. Même disposition que `Object` dans `shaders/objects.vert`.
#[repr(C)]
#[derive(Clone, Copy, NoUninit)]
struct Object {
    world_from_object: Mat4,
    /// Le quatrième nombre ne sert pas : en GLSL, un `vec3` occuperait la même place.
    color: Vec4,
}

/// Où se trouve une forme dans les buffers communs à toutes.
struct MeshRange {
    first_index: u32,
    index_count: u32,
    first_vertex: i32,
}

const BACKGROUND: [f32; 4] = [0.01, 0.01, 0.03, 1.0];

/// Les bindings du shader.
const CAMERA: u32 = 0;
const OBJECTS: u32 = 1;

const SHADERS: [(&str, VkShaderStageFlags); 2] = [
    (concat!(env!("CARGO_MANIFEST_DIR"), "/examples/004_solar_system/shaders/objects.vert.spv"), VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT),
    (concat!(env!("CARGO_MANIFEST_DIR"), "/examples/004_solar_system/shaders/objects.frag.spv"), VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT),
];

/// Dessine les objets de la `SceneView`, quels qu'ils soient : rien ici ne parle de planètes.
pub struct ObjectsRenderer {
    /// Toutes les formes, à la suite.
    vertices: Buffer,
    indices: Buffer,
    /// Dans l'ordre de `Shape::ALL`.
    ranges: Vec<MeshRange>,

    layout: PipelineLayout,
    pipeline: Pipeline,

    /// Un par frame en vol : la caméra et les objets changent de place à chaque frame, et le GPU lit encore les sets des précédentes.
    frame_sets: Vec<DescriptorSet>,
}

impl ObjectsRenderer {
    pub fn new(context: &RenderContext) -> Result<Self, VkError> {
        let device = context.device;
        let (mesh, ranges) = merge(Shape::ALL.map(Shape::mesh));

        let set_layout = DescriptorSetLayout::new(
            device,
            &[
                VkDescriptorSetLayoutBinding::new(CAMERA, VkDescriptorType::VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER, VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT),
                VkDescriptorSetLayoutBinding::new(OBJECTS, VkDescriptorType::VK_DESCRIPTOR_TYPE_STORAGE_BUFFER, VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT),
            ],
        )?;
        let pool = DescriptorPool::new(device, &DescriptorPoolDescription::default())?;
        let frame_sets = (0..context.frames_in_flight).map(|_| pool.allocate_descriptor_set(&set_layout)).collect::<Result<_, _>>()?;
        let layout = PipelineLayout::new(device, &PipelineLayoutDescription { set_layouts: &[&set_layout], push_constant_ranges: &[] })?;

        Ok(Self {
            vertices: create_buffer(device, VkBufferUsageFlags::VK_BUFFER_USAGE_VERTEX_BUFFER_BIT, &mesh.vertices)?,
            indices: create_buffer(device, VkBufferUsageFlags::VK_BUFFER_USAGE_INDEX_BUFFER_BIT, &mesh.indices)?,
            ranges,
            pipeline: create_pipeline(context, &layout)?,
            layout,
            frame_sets,
        })
    }
}

impl Renderer for ObjectsRenderer {
    fn render(&mut self, frame: &RenderFrame) -> Result<(), GameError> {
        let RenderFrame { commands, image, depth, size, .. } = frame;

        // Les objets de même forme se suivent : un seul appel les dessine tous.
        let mut views: Vec<_> = frame.view.objects.iter().collect();
        views.sort_unstable_by_key(|object| object.shape as usize);
        let objects: Vec<_> = views.iter().map(|object| Object { world_from_object: object.world_from_object, color: object.color.extend(1.0) }).collect();

        let clip_from_world: Mat4 = frame.view.cameras.main().clip_from_world(frame.aspect_ratio());
        let frame_set = &self.frame_sets[frame.index];
        frame_set.link(CAMERA, &frame.arena.push(&[clip_from_world])?)?;
        frame_set.link(OBJECTS, &frame.arena.push(&objects)?)?;

        commands.transition_image_layout(*image, VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL);
        commands.transition_image_layout(*depth, VkImageLayout::VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL);
        commands.begin_rendering(size, Some(VkRenderingAttachmentInfo::depth(depth.image_view()?.handle())), &[VkRenderingAttachmentInfo::color(image.image_view_handle(), BACKGROUND)]);
        commands.set_viewport_and_scissor(size);
        commands.bind_graphic_pipeline(&self.pipeline);
        commands.bind_graphic_descriptor_sets(&self.layout, 0, &[frame_set], &[]);
        commands.bind_vertex_buffers(0, &[(&self.vertices, 0)]);
        commands.bind_index_buffer(&self.indices, 0, VkIndexType::VK_INDEX_TYPE_UINT32);

        let mut first_object = 0;
        for group in views.chunk_by(|a, b| a.shape == b.shape) {
            let range = &self.ranges[group[0].shape as usize];
            let count = group.len() as u32;
            commands.draw_indexed(range.index_count, count, range.first_index, range.first_vertex, first_object);
            first_object += count;
        }
        commands.end_rendering();
        Ok(())
    }
}

/// Met plusieurs meshes à la suite, pour ne lier qu'un buffer de sommets et un d'indices.
fn merge(meshes: impl IntoIterator<Item = Mesh>) -> (Mesh, Vec<MeshRange>) {
    let mut merged = Mesh::default();
    let mut ranges = Vec::new();
    for mesh in meshes {
        // Les indices restent ceux du mesh seul : `first_vertex` leur est ajouté par le GPU.
        ranges.push(MeshRange {
            first_index: merged.indices.len() as u32,
            index_count: mesh.indices.len() as u32,
            first_vertex: merged.vertices.len() as i32,
        });
        merged.vertices.extend(mesh.vertices);
        merged.indices.extend(mesh.indices);
    }
    (merged, ranges)
}

/// Un buffer que le CPU remplit directement. Pour de gros objets, mieux vaut une mémoire réservée au GPU et une copie.
fn create_buffer<T: Copy>(device: &Device, usage: VkBufferUsageFlags, content: &[T]) -> Result<Buffer, VkError> {
    let mut buffer = Buffer::new(device, &BufferDescription::new(size_of_val(content) as u64, usage), MemoryAccess::CpuWrite)?;
    buffer.map_and_write(content)?;
    Ok(buffer)
}

fn create_pipeline(context: &RenderContext, layout: &PipelineLayout) -> Result<Pipeline, VkError> {
    let vec3 = |location, offset| VkVertexInputAttributeDescription::new(0, location, VkFormat::VK_FORMAT_R32G32B32_SFLOAT, offset as u32);

    let description = PipelineDescription {
        shaders: &SHADERS.map(|(path, stage)| (Path::new(path), stage)),
        vertex_input_binding_description: &[VkVertexInputBindingDescription { binding: 0, stride: size_of::<Vertex>() as u32, input_rate: VkVertexInputRate::VK_VERTEX_INPUT_RATE_VERTEX }],
        vertex_input_attribute_description: &[vec3(0, offset_of!(Vertex, position)), vec3(1, offset_of!(Vertex, normal))],
        rendering_color_attachment_formats: &[context.format],
        rendering_depth_attachment_format: context.depth_format,
        ..Default::default()
    };
    Pipeline::new(context.device, layout, &description)
}
