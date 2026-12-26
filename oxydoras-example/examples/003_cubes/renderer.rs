use std::mem::offset_of;
use std::path::Path;

use oxydoras_core::error::GameError;
use oxydoras_core::glam::{Mat4, Vec3};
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

/// Un sommet du cube. Même disposition que les deux premières entrées de `shaders/cubes.vert`.
#[repr(C)]
#[derive(Clone, Copy)]
struct Vertex {
    position: Vec3,
    /// La direction vers laquelle regarde la face.
    normal: Vec3,
}

/// Un cube de la scène : les deux entrées suivantes du shader.
#[repr(C)]
#[derive(Clone, Copy)]
struct Cube {
    position: Vec3,
    color: Vec3,
}

const BACKGROUND: [f32; 4] = [0.02, 0.02, 0.05, 1.0];

/// Le binding de la caméra dans le shader.
const CAMERA: u32 = 0;

const SHADERS: [(&str, VkShaderStageFlags); 2] = [
    (concat!(env!("CARGO_MANIFEST_DIR"), "/examples/003_cubes/shaders/cubes.vert.spv"), VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT),
    (concat!(env!("CARGO_MANIFEST_DIR"), "/examples/003_cubes/shaders/cubes.frag.spv"), VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT),
];

pub struct CubesRenderer {
    // Ces objets ne changent jamais : un seul exemplaire suffit.
    vertices: Buffer,
    indices: Buffer,
    index_count: u32,
    cubes: Buffer,
    cube_count: u32,
    layout: PipelineLayout,
    pipeline: Pipeline,

    /// Un par frame en vol : la matrice de la caméra change de place à chaque frame, et le GPU lit encore les sets des précédentes.
    camera_sets: Vec<DescriptorSet>,
}

impl CubesRenderer {
    pub fn new(context: &RenderContext) -> Result<Self, VkError> {
        let device = context.device;
        let (vertices, indices) = cube_mesh();
        let cubes = scene();

        let camera_layout = DescriptorSetLayout::new(device, &[VkDescriptorSetLayoutBinding::new(CAMERA, VkDescriptorType::VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER, VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT)])?;
        let pool = DescriptorPool::new(device, &DescriptorPoolDescription::default())?;
        let camera_sets = (0..context.frames_in_flight).map(|_| pool.allocate_descriptor_set(&camera_layout)).collect::<Result<_, _>>()?;
        let layout = PipelineLayout::new(device, &PipelineLayoutDescription { set_layouts: &[&camera_layout], push_constant_ranges: &[] })?;

        Ok(Self {
            vertices: create_buffer(device, VkBufferUsageFlags::VK_BUFFER_USAGE_VERTEX_BUFFER_BIT, &vertices)?,
            indices: create_buffer(device, VkBufferUsageFlags::VK_BUFFER_USAGE_INDEX_BUFFER_BIT, &indices)?,
            index_count: indices.len() as u32,
            cubes: create_buffer(device, VkBufferUsageFlags::VK_BUFFER_USAGE_VERTEX_BUFFER_BIT, &cubes)?,
            cube_count: cubes.len() as u32,
            pipeline: create_pipeline(context, &layout)?,
            layout,
            camera_sets,
        })
    }
}

impl Renderer for CubesRenderer {
    fn render(&mut self, frame: &RenderFrame) -> Result<(), GameError> {
        let RenderFrame { commands, image, depth, size, .. } = frame;

        // La caméra du jeu devient une matrice, copiée là où le shader la lira.
        let clip_from_world: Mat4 = frame.view.cameras.main().clip_from_world(frame.aspect_ratio());
        let camera_set = &self.camera_sets[frame.index];
        camera_set.link(CAMERA, &frame.arena.push(&[clip_from_world])?)?;

        commands.transition_image_layout(*image, VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL);
        commands.transition_image_layout(*depth, VkImageLayout::VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL);
        commands.begin_rendering(size, Some(VkRenderingAttachmentInfo::depth(depth.image_view()?.handle())), &[VkRenderingAttachmentInfo::color(image.image_view_handle(), BACKGROUND)]);
        commands.set_viewport_and_scissor(size);
        commands.bind_graphic_pipeline(&self.pipeline);
        commands.bind_graphic_descriptor_sets(&self.layout, 0, &[camera_set], &[]);
        commands.bind_vertex_buffers(0, &[(&self.vertices, 0), (&self.cubes, 0)]);
        commands.bind_index_buffer(&self.indices, 0, VkIndexType::VK_INDEX_TYPE_UINT16);
        // Un seul appel dessine tous les cubes : le même mesh, une fois par élément de `cubes`.
        commands.draw_indexed(self.index_count, self.cube_count, 0, 0, 0);
        commands.end_rendering();
        Ok(())
    }
}

/// Un cube d'un mètre de côté, centré sur l'origine. Chaque face a ses quatre sommets, car sa normale lui est propre.
fn cube_mesh() -> (Vec<Vertex>, Vec<u16>) {
    let (mut vertices, mut indices) = (Vec::new(), Vec::new());
    for normal in [Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Y, Vec3::Z, Vec3::NEG_Z] {
        // Deux bords de la face, choisis pour que ses sommets tournent dans le sens inverse des aiguilles d'une montre, vus de dehors :
        // `Pipeline` ne dessine que ce côté.
        let u = normal.any_orthonormal_vector();
        let v = normal.cross(u);
        let first = vertices.len() as u16;
        vertices.extend([-u - v, u - v, u + v, -u + v].map(|corner| Vertex { position: (normal + corner) / 2.0, normal }));
        indices.extend([0, 1, 2, 2, 3, 0].map(|index| first + index));
    }
    (vertices, indices)
}

/// Sept rangées de sept cubes, comme un sol vallonné.
fn scene() -> Vec<Cube> {
    let mut cubes = Vec::new();
    for z in -3..=3 {
        for x in -3..=3 {
            let (x, z) = (x as f32, z as f32);
            cubes.push(Cube {
                position: Vec3::new(x * 2.0, (x * 0.9).sin() + (z * 0.9).cos(), z * 2.0),
                color: Vec3::new(0.5 + x / 6.0, 0.5, 0.5 + z / 6.0),
            });
        }
    }
    cubes
}

/// Un buffer que le CPU remplit directement. Pour de gros objets, mieux vaut une mémoire réservée au GPU et une copie.
fn create_buffer<T: Copy>(device: &Device, usage: VkBufferUsageFlags, content: &[T]) -> Result<Buffer, VkError> {
    let mut buffer = Buffer::new(device, &BufferDescription::new(size_of_val(content) as u64, usage), MemoryAccess::CpuWrite)?;
    buffer.map_and_write(content)?;
    Ok(buffer)
}

fn create_pipeline(context: &RenderContext, layout: &PipelineLayout) -> Result<Pipeline, VkError> {
    let vec3 = |binding, location, offset| VkVertexInputAttributeDescription::new(binding, location, VkFormat::VK_FORMAT_R32G32B32_SFLOAT, offset as u32);

    let description = PipelineDescription {
        shaders: &SHADERS.map(|(path, stage)| (Path::new(path), stage)),
        // Deux buffers : le premier avance à chaque sommet, le second à chaque cube.
        vertex_input_binding_description: &[
            VkVertexInputBindingDescription { binding: 0, stride: size_of::<Vertex>() as u32, input_rate: VkVertexInputRate::VK_VERTEX_INPUT_RATE_VERTEX },
            VkVertexInputBindingDescription { binding: 1, stride: size_of::<Cube>() as u32, input_rate: VkVertexInputRate::VK_VERTEX_INPUT_RATE_INSTANCE },
        ],
        vertex_input_attribute_description: &[vec3(0, 0, offset_of!(Vertex, position)), vec3(0, 1, offset_of!(Vertex, normal)), vec3(1, 2, offset_of!(Cube, position)), vec3(1, 3, offset_of!(Cube, color))],
        rendering_color_attachment_formats: &[context.format],
        // Avec un format de profondeur, le pipeline compare et retient la profondeur de chaque pixel.
        rendering_depth_attachment_format: context.depth_format,
        ..Default::default()
    };
    Pipeline::new(context.device, layout, &description)
}
