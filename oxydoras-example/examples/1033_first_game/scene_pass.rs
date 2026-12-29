use std::mem::offset_of;
use std::path::Path;

use bytemuck::NoUninit;
use oxydoras_core::error::GameError;
use oxydoras_core::glam::Mat4;
use oxydoras_core::rendering::mesh::Vertex;
use oxydoras_core::rendering::{RenderContext, Skin, SortedObjects, push_lighting};
use oxydoras_core::rendering::graph::{GraphImage, Pass, PassFrame};
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::descriptor_set::DescriptorSet;
use oxydoras_ext_vulkan::toolkit::descriptor_set::descriptor_pool::{DescriptorPool, DescriptorPoolDescription};
use oxydoras_ext_vulkan::toolkit::descriptor_set::descriptor_set_layout::DescriptorSetLayout;
use oxydoras_ext_vulkan::toolkit::pipeline::pipeline_layout::{PipelineLayout, PipelineLayoutDescription};
use oxydoras_ext_vulkan::toolkit::pipeline::{Pipeline, PipelineDescription};
use oxydoras_ext_vulkan::toolkit::vk::{VkDescriptorSetLayoutBinding, VkDescriptorType, VkFormat, VkPipelineColorBlendAttachmentState, VkShaderStageFlags, VkVertexInputAttributeDescription, VkVertexInputBindingDescription, VkVertexInputRate};

use crate::renderer::Resources;

/// Un objet, tel que le shader le lit. Même disposition que `Object` dans `scene.vert`.
#[repr(C)]
#[derive(Clone, Copy, NoUninit)]
struct Object {
    world_from_object: Mat4,
    material: u32,
    /// Où trouver ses os, et ceux que suivent ses sommets.
    skin: Skin,
    padding: u32,
}

/// Les bindings du shader.
const CAMERA: u32 = 0;
const OBJECTS: u32 = 1;
const MATERIALS: u32 = 2;
const LIGHTING: u32 = 3;
const JOINT_MATRICES: u32 = 4;
const VERTEX_JOINTS: u32 = 5;

/// Les deux chemins à changer quand on copie ce fichier dans un autre crate.
const SHADERS: [(&str, VkShaderStageFlags); 2] = [
    (concat!(env!("CARGO_MANIFEST_DIR"), "/examples/1033_first_game/shaders/scene.vert.spv"), VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT),
    (concat!(env!("CARGO_MANIFEST_DIR"), "/examples/1033_first_game/shaders/scene.frag.spv"), VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT),
];

/// Dessine les objets de la `SceneView`, éclairés, avec deux pipelines : un pour ce qui est opaque, et un pour ce qui est transparent. Elle ne connaît
/// pas les règles du jeu : elle convient à n'importe quelle scène.
pub struct ScenePass {
    color: GraphImage,
    depth: GraphImage,
    layout: PipelineLayout,
    opaque: Pipeline,
    blended: Pipeline,
    /// Un par frame en vol.
    frame_sets: Vec<DescriptorSet>,
}

impl ScenePass {
    pub fn new(context: &RenderContext, resources: &Resources, color: GraphImage, depth: GraphImage) -> Result<Self, VkError> {
        let device = context.device;
        let set_layout = DescriptorSetLayout::new(
            device,
            &[
                VkDescriptorSetLayoutBinding::new(CAMERA, VkDescriptorType::VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER, VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT),
                VkDescriptorSetLayoutBinding::new(OBJECTS, VkDescriptorType::VK_DESCRIPTOR_TYPE_STORAGE_BUFFER, VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT),
                VkDescriptorSetLayoutBinding::new(MATERIALS, VkDescriptorType::VK_DESCRIPTOR_TYPE_STORAGE_BUFFER, VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT),
                VkDescriptorSetLayoutBinding::new(LIGHTING, VkDescriptorType::VK_DESCRIPTOR_TYPE_STORAGE_BUFFER, VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT),
                VkDescriptorSetLayoutBinding::new(JOINT_MATRICES, VkDescriptorType::VK_DESCRIPTOR_TYPE_STORAGE_BUFFER, VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT),
                VkDescriptorSetLayoutBinding::new(VERTEX_JOINTS, VkDescriptorType::VK_DESCRIPTOR_TYPE_STORAGE_BUFFER, VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT),
            ],
        )?;
        let pool = DescriptorPool::new(device, &DescriptorPoolDescription::default())?;
        let frame_sets = (0..context.frames_in_flight).map(|_| pool.allocate_descriptor_set(&set_layout)).collect::<Result<_, _>>()?;
        let layout = PipelineLayout::new(device, &PipelineLayoutDescription { set_layouts: &[&set_layout, resources.textures.set_layout()], push_constant_ranges: &[] })?;

        let (vec2, vec3, vec4) = (VkFormat::VK_FORMAT_R32G32_SFLOAT, VkFormat::VK_FORMAT_R32G32B32_SFLOAT, VkFormat::VK_FORMAT_R32G32B32A32_SFLOAT);
        let attribute = |location, format, offset| VkVertexInputAttributeDescription::new(0, location, format, offset as u32);
        let opaque = PipelineDescription {
            shaders: &SHADERS.map(|(path, stage)| (Path::new(path), stage)),
            vertex_input_binding_description: &[VkVertexInputBindingDescription { binding: 0, stride: size_of::<Vertex>() as u32, input_rate: VkVertexInputRate::VK_VERTEX_INPUT_RATE_VERTEX }],
            vertex_input_attribute_description: &[
                attribute(0, vec3, offset_of!(Vertex, position)),
                attribute(1, vec3, offset_of!(Vertex, normal)),
                attribute(2, vec2, offset_of!(Vertex, uv)),
                attribute(3, vec4, offset_of!(Vertex, tangent)),
            ],
            rendering_color_attachment_formats: &[color.format()],
            rendering_depth_attachment_format: depth.format(),
            // Les faces à dessiner changent d'un objet à l'autre : `SortedObjects` les choisit.
            dynamic_states: &SortedObjects::DYNAMIC_STATES,
            ..Default::default()
        };
        let blended = PipelineDescription {
            color_blend_attachment_states: &[VkPipelineColorBlendAttachmentState::with_blending()],
            // Une vitre est cachée par un mur, mais ne cache pas la vitre suivante.
            depth_write_enable: false,
            ..opaque
        };
        Ok(Self {
            color,
            depth,
            opaque: Pipeline::new(device, &layout, &opaque)?,
            blended: Pipeline::new(device, &layout, &blended)?,
            layout,
            frame_sets,
        })
    }
}

impl Pass<Resources> for ScenePass {
    fn name(&self) -> &str {
        "scène"
    }

    fn writes(&self) -> Vec<GraphImage> {
        vec![self.color, self.depth]
    }

    fn record(&mut self, PassFrame { frame, .. }: &PassFrame, resources: &Resources) -> Result<(), GameError> {
        let camera = frame.view.cameras.main();
        // Les opaques, puis les transparents, du plus loin au plus près. Le shader doit recevoir les objets dans le même ordre.
        let sorted = SortedObjects::new(&frame.view.objects, camera, &resources.materials, &resources.meshes);
        let objects: Vec<_> = sorted
            .objects()
            .iter()
            .map(|object| Object {
                world_from_object: object.world_from_object,
                material: resources.materials.index(object.material),
                skin: resources.meshes.skin(object),
                padding: 0,
            })
            .collect();

        let clip_from_world: Mat4 = camera.clip_from_world(frame.aspect_ratio());
        let frame_set = &self.frame_sets[frame.index];
        frame_set.link(CAMERA, &frame.arena.push(&[clip_from_world])?)?;
        frame_set.link(OBJECTS, &frame.arena.push(&objects)?)?;
        frame_set.link(MATERIALS, resources.materials.buffer())?;
        // Une fois par caméra : les reflets dépendent d'où on regarde.
        frame_set.link(LIGHTING, &push_lighting(frame, camera)?)?;
        // Les os bougent : ils partent à chaque frame. Les poids ne changent pas : ils sont déjà sur le GPU.
        frame_set.link(JOINT_MATRICES, &frame.arena.push(&frame.view.joint_matrices)?)?;
        frame_set.link(VERTEX_JOINTS, resources.meshes.vertex_joints())?;

        frame.commands.bind_graphic_descriptor_sets(&self.layout, 0, &[frame_set, resources.textures.set()], &[]);
        frame.commands.bind_graphic_pipeline(&self.opaque);
        sorted.draw_opaque(frame, &resources.meshes)?;
        // Les deux pipelines ont le même layout : les descriptor sets restent liés.
        frame.commands.bind_graphic_pipeline(&self.blended);
        sorted.draw_blended(frame, &resources.meshes)?;
        Ok(())
    }
}
