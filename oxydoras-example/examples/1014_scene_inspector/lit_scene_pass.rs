use std::mem::offset_of;
use std::path::Path;

use bytemuck::NoUninit;
use oxydoras_core::error::GameError;
use oxydoras_core::glam::{Mat4, Vec3};
use oxydoras_core::rendering::mesh::Vertex;
use oxydoras_core::rendering::RenderContext;
use oxydoras_core::rendering::graph::{GraphImage, Pass, PassFrame};
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::descriptor_set::DescriptorSet;
use oxydoras_ext_vulkan::toolkit::descriptor_set::descriptor_pool::{DescriptorPool, DescriptorPoolDescription};
use oxydoras_ext_vulkan::toolkit::descriptor_set::descriptor_set_layout::DescriptorSetLayout;
use oxydoras_ext_vulkan::toolkit::pipeline::pipeline_layout::{PipelineLayout, PipelineLayoutDescription};
use oxydoras_ext_vulkan::toolkit::pipeline::{Pipeline, PipelineDescription};
use oxydoras_ext_vulkan::toolkit::vk::{VkDescriptorSetLayoutBinding, VkDescriptorType, VkFormat, VkShaderStageFlags, VkVertexInputAttributeDescription, VkVertexInputBindingDescription, VkVertexInputRate};

use crate::renderer::Resources;

/// Une lampe, telle que le shader la lit. Même disposition que `Lamp` dans `lit_objects.frag`.
#[repr(C)]
#[derive(Clone, Copy, NoUninit)]
pub struct Lamp {
    position: Vec3,
    padding: f32,
    light: Vec3,
    padding_2: f32,
}

impl Lamp {
    /// `light` : sa couleur, multipliée par sa puissance.
    pub fn new(position: Vec3, light: Vec3) -> Self {
        Self { position, padding: 0.0, light, padding_2: 0.0 }
    }
}

/// Un objet, tel que le shader le lit. Même disposition que `Object` dans `lit_objects.vert`.
#[repr(C)]
#[derive(Clone, Copy, NoUninit)]
struct Object {
    world_from_object: Mat4,
    material: u32,
    padding: [u32; 3],
}

/// Les bindings du shader.
const CAMERA: u32 = 0;
const OBJECTS: u32 = 1;
const MATERIALS: u32 = 2;
const LAMPS: u32 = 3;

const SHADERS: [(&str, VkShaderStageFlags); 2] = [
    (concat!(env!("CARGO_MANIFEST_DIR"), "/examples/1014_scene_inspector/shaders/lit_objects.vert.spv"), VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT),
    (concat!(env!("CARGO_MANIFEST_DIR"), "/examples/1014_scene_inspector/shaders/lit_objects.frag.spv"), VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT),
];

/// Dessine les objets de la `SceneView`, éclairés par des lampes. Elle ne sait rien du HDR : seul le format de `color` change.
pub struct LitScenePass {
    color: GraphImage,
    depth: GraphImage,
    lamps: Vec<Lamp>,
    layout: PipelineLayout,
    pipeline: Pipeline,
    /// Un par frame en vol.
    frame_sets: Vec<DescriptorSet>,
}

impl LitScenePass {
    pub fn new(context: &RenderContext, color: GraphImage, depth: GraphImage, lamps: Vec<Lamp>) -> Result<Self, VkError> {
        let device = context.device;
        let (vertex, fragment) = (VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT, VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT);
        let storage = VkDescriptorType::VK_DESCRIPTOR_TYPE_STORAGE_BUFFER;
        let set_layout = DescriptorSetLayout::new(
            device,
            &[
                VkDescriptorSetLayoutBinding::new(CAMERA, VkDescriptorType::VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER, vertex),
                VkDescriptorSetLayoutBinding::new(OBJECTS, storage, vertex),
                VkDescriptorSetLayoutBinding::new(MATERIALS, storage, fragment),
                VkDescriptorSetLayoutBinding::new(LAMPS, storage, fragment),
            ],
        )?;
        let pool = DescriptorPool::new(device, &DescriptorPoolDescription::default())?;
        let frame_sets = (0..context.frames_in_flight).map(|_| pool.allocate_descriptor_set(&set_layout)).collect::<Result<_, _>>()?;
        let layout = PipelineLayout::new(device, &PipelineLayoutDescription { set_layouts: &[&set_layout], push_constant_ranges: &[] })?;

        let attribute = |location, offset| VkVertexInputAttributeDescription::new(0, location, VkFormat::VK_FORMAT_R32G32B32_SFLOAT, offset as u32);
        let description = PipelineDescription {
            shaders: &SHADERS.map(|(path, stage)| (Path::new(path), stage)),
            vertex_input_binding_description: &[VkVertexInputBindingDescription { binding: 0, stride: size_of::<Vertex>() as u32, input_rate: VkVertexInputRate::VK_VERTEX_INPUT_RATE_VERTEX }],
            vertex_input_attribute_description: &[attribute(0, offset_of!(Vertex, position)), attribute(1, offset_of!(Vertex, normal))],
            rendering_color_attachment_formats: &[color.format()],
            rendering_depth_attachment_format: depth.format(),
            ..Default::default()
        };
        Ok(Self { color, depth, lamps, pipeline: Pipeline::new(device, &layout, &description)?, layout, frame_sets })
    }
}

impl Pass<Resources> for LitScenePass {
    fn name(&self) -> &str {
        "scène éclairée"
    }

    fn writes(&self) -> Vec<GraphImage> {
        vec![self.color, self.depth]
    }

    fn record(&mut self, PassFrame { frame, .. }: &PassFrame, resources: &Resources) -> Result<(), GameError> {
        // Les objets de même mesh se suivent : le GPU les dessine alors ensemble.
        let mut views: Vec<_> = frame.view.objects.iter().collect();
        views.sort_unstable_by_key(|object| object.mesh);
        let objects: Vec<_> = views
            .iter()
            .map(|object| Object {
                world_from_object: object.world_from_object,
                material: resources.materials.index(object.material),
                padding: [0; 3],
            })
            .collect();

        let clip_from_world: Mat4 = frame.view.cameras.main().clip_from_world(frame.aspect_ratio());
        let frame_set = &self.frame_sets[frame.index];
        frame_set.link(CAMERA, &frame.arena.push(&[clip_from_world])?)?;
        frame_set.link(OBJECTS, &frame.arena.push(&objects)?)?;
        frame_set.link(MATERIALS, resources.materials.buffer())?;
        frame_set.link(LAMPS, &frame.arena.push(&self.lamps)?)?;

        frame.commands.bind_graphic_pipeline(&self.pipeline);
        frame.commands.bind_graphic_descriptor_sets(&self.layout, 0, &[frame_set], &[]);
        resources.meshes.draw_objects(frame, 0, views, &resources.materials)?;
        Ok(())
    }
}
