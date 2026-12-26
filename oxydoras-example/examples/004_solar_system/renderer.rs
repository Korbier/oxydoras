use std::mem::offset_of;
use std::path::Path;

use bytemuck::NoUninit;
use oxydoras_core::asset::MeshUpdates;
use oxydoras_core::error::GameError;
use oxydoras_core::glam::{Mat4, Vec4};
use oxydoras_core::mesh::Vertex;
use oxydoras_core::render::{GpuMeshes, RenderContext, RenderFrame, Renderer};
use oxydoras_vulkan::errors::vk_error::VkError;
use oxydoras_vulkan::toolkit::descriptor_set::DescriptorSet;
use oxydoras_vulkan::toolkit::descriptor_set::descriptor_pool::{DescriptorPool, DescriptorPoolDescription};
use oxydoras_vulkan::toolkit::descriptor_set::descriptor_set_layout::DescriptorSetLayout;
use oxydoras_vulkan::toolkit::pipeline::pipeline_layout::{PipelineLayout, PipelineLayoutDescription};
use oxydoras_vulkan::toolkit::pipeline::{Pipeline, PipelineDescription};
use oxydoras_vulkan::toolkit::vk::{VkDescriptorSetLayoutBinding, VkDescriptorType, VkFormat, VkImageLayout, VkRenderingAttachmentInfo, VkShaderStageFlags, VkVertexInputAttributeDescription, VkVertexInputBindingDescription, VkVertexInputRate};

/// Un objet, tel que le shader le lit. Même disposition que `Object` dans `shaders/objects.vert`.
#[repr(C)]
#[derive(Clone, Copy, NoUninit)]
struct Object {
    world_from_object: Mat4,
    /// Le quatrième nombre ne sert pas : en GLSL, un `vec3` occuperait la même place.
    color: Vec4,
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
    meshes: GpuMeshes,
    layout: PipelineLayout,
    pipeline: Pipeline,

    /// Un par frame en vol : la caméra et les objets changent de place à chaque frame, et le GPU lit encore les sets des précédentes.
    frame_sets: Vec<DescriptorSet>,
}

impl ObjectsRenderer {
    pub fn new(context: &RenderContext, updates: MeshUpdates) -> Result<Self, VkError> {
        let device = context.device;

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

        Ok(Self { meshes: GpuMeshes::new(context, updates)?, pipeline: create_pipeline(context, &layout)?, layout, frame_sets })
    }
}

impl Renderer for ObjectsRenderer {
    fn render(&mut self, frame: &RenderFrame) -> Result<(), GameError> {
        let RenderFrame { commands, image, depth, size, .. } = frame;

        // Les meshes arrivés depuis la dernière frame. Vulkan interdit de les copier une fois le dessin commencé.
        self.meshes.update(frame)?;

        // Les objets de même mesh se suivent : un seul appel les dessine tous.
        let mut views: Vec<_> = frame.view.objects.iter().collect();
        views.sort_unstable_by_key(|object| object.mesh);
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
        // Une seule fois : tous les meshes sont dans les mêmes buffers.
        self.meshes.bind(commands);

        let mut first_object = 0;
        for group in views.chunk_by(|a, b| a.mesh == b.mesh) {
            let count = group.len() as u32;
            // Un mesh enlevé par le jeu n'a plus de place : ses objets ne sont pas dessinés.
            if let Some(range) = self.meshes.range(group[0].mesh) {
                commands.draw_indexed(range.index_count, count, range.first_index, range.vertex_offset, first_object);
            }
            first_object += count;
        }
        commands.end_rendering();
        Ok(())
    }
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
