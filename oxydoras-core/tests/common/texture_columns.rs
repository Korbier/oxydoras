//! Dessiner côte à côte quatre matériaux avec leur texture, puis relire leurs couleurs.

use std::path::Path;
use oxydoras_core::rendering::asset::{AssetUpdates, Assets, Handle, Material};
use oxydoras_core::error::{CoreError, GameError};
use oxydoras_core::glam::{Mat4, Vec2, Vec3};
use oxydoras_core::rendering::mesh::{Mesh, Vertex};
use oxydoras_core::rendering::{GpuMaterials, GpuMeshes, GpuTextures, RenderContext, RenderFrame, Renderer};
use oxydoras_core::scene::{ObjectView, SceneView};
use oxydoras_ext_vulkan::toolkit::context::device::DeviceDescription;
use oxydoras_ext_vulkan::toolkit::descriptor_set::DescriptorSet;
use oxydoras_ext_vulkan::toolkit::descriptor_set::descriptor_pool::{DescriptorPool, DescriptorPoolDescription};
use oxydoras_ext_vulkan::toolkit::descriptor_set::descriptor_set_layout::DescriptorSetLayout;
use oxydoras_ext_vulkan::toolkit::pipeline::pipeline_layout::{PipelineLayout, PipelineLayoutDescription};
use oxydoras_ext_vulkan::toolkit::pipeline::{Pipeline, PipelineDescription};
use oxydoras_ext_vulkan::toolkit::vk::{VkDescriptorSetLayoutBinding, VkDescriptorType, VkFormat, VkShaderStageFlags, VkVertexInputAttributeDescription, VkVertexInputBindingDescription, VkVertexInputRate};

use crate::picture::{FORMAT, Picture, draw_picture, draw_views_with_budget};

const FRAGMENT: VkShaderStageFlags = VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT;
const SHADERS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/shaders");

/// Une colonne de 2 × 2 pixels par objet, qui montre toute sa texture.
const COLUMNS: u32 = 4;
const SIDE: u32 = 2;

fn column(index: u32) -> Mesh {
    let left = index as f32 / COLUMNS as f32 * 2.0 - 1.0;
    let vertex = |u: f32, v: f32| Vertex {
        position: Vec3::new(left + u * 2.0 / COLUMNS as f32, v * 2.0 - 1.0, 0.0),
        normal: Vec3::Z,
        uv: Vec2::new(u, v),
        ..Default::default()
    };
    Mesh {
        vertices: vec![vertex(0.0, 0.0), vertex(1.0, 0.0), vertex(1.0, 1.0), vertex(0.0, 1.0)],
        indices: vec![0, 1, 2, 2, 3, 0, 0, 2, 1, 2, 0, 3],
        ..Default::default()
    } // visible des deux côtés
}

struct TextureRenderer {
    meshes: GpuMeshes,
    textures: GpuTextures,
    materials: GpuMaterials,
    frame_sets: Vec<DescriptorSet>,
    layout: PipelineLayout,
    pipeline: Pipeline,
    picture: Picture,
}

impl TextureRenderer {
    fn new(context: &RenderContext, updates: AssetUpdates, picture: Picture, fragment_shader: &str) -> Result<Self, GameError> {
        let textures = GpuTextures::new(context, updates.textures)?;
        let set_layout = DescriptorSetLayout::new(context.device, &[VkDescriptorSetLayoutBinding::new(0, VkDescriptorType::VK_DESCRIPTOR_TYPE_STORAGE_BUFFER, FRAGMENT)])?;
        let pool = DescriptorPool::new(context.device, &DescriptorPoolDescription::default())?;
        let frame_sets = (0..context.frames_in_flight).map(|_| pool.allocate_descriptor_set(&set_layout)).collect::<Result<_, _>>()?;
        let layout = PipelineLayout::new(context.device, &PipelineLayoutDescription { set_layouts: &[&set_layout, textures.set_layout()], push_constant_ranges: &[] })?;
        let attribute = |binding, location, format, offset| VkVertexInputAttributeDescription::new(binding, location, format, offset as u32);
        let folder = Path::new(SHADERS);
        let description = PipelineDescription {
            shaders: &[(&folder.join("texture.vert.spv"), VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT), (&folder.join(fragment_shader), FRAGMENT)],
            vertex_input_binding_description: &[
                VkVertexInputBindingDescription { binding: 0, stride: size_of::<Vertex>() as u32, input_rate: VkVertexInputRate::VK_VERTEX_INPUT_RATE_VERTEX },
                // Le numéro du matériau, un par objet.
                VkVertexInputBindingDescription { binding: 1, stride: size_of::<u32>() as u32, input_rate: VkVertexInputRate::VK_VERTEX_INPUT_RATE_INSTANCE },
            ],
            vertex_input_attribute_description: &[
                attribute(0, 0, VkFormat::VK_FORMAT_R32G32_SFLOAT, 0),
                attribute(0, 1, VkFormat::VK_FORMAT_R32G32_SFLOAT, std::mem::offset_of!(Vertex, uv)),
                attribute(1, 2, VkFormat::VK_FORMAT_R32_UINT, 0),
            ],
            rendering_color_attachment_formats: &[FORMAT],
            ..Default::default()
        };
        let pipeline = Pipeline::new(context.device, &layout, &description)?;
        Ok(Self {
            meshes: GpuMeshes::new(context, updates.meshes)?,
            textures,
            materials: GpuMaterials::new(context, updates.materials)?,
            frame_sets,
            layout,
            pipeline,
            picture,
        })
    }
}

impl Renderer for TextureRenderer {
    fn render(&mut self, frame: &RenderFrame) -> Result<(), GameError> {
        self.meshes.update(frame)?;
        self.textures.update(frame)?;
        self.materials.update(frame, &self.textures)?;

        let objects = &frame.view.objects;
        let numbers: Vec<u32> = objects.iter().map(|object| self.materials.index(object.material)).collect();
        let numbers = frame.arena.push(&numbers)?;
        let frame_set = &self.frame_sets[frame.index];
        frame_set.link(0, self.materials.buffer())?;

        self.picture.begin(frame)?;
        frame.commands.bind_graphic_pipeline(&self.pipeline);
        frame.commands.bind_graphic_descriptor_sets(&self.layout, 0, &[frame_set, self.textures.set()], &[]);
        frame.commands.bind_vertex_buffers(1, &[(numbers.buffer, numbers.offset)]);
        self.meshes.draw_objects(frame, 0, objects, &self.materials)?;
        self.picture.end(frame);
        Ok(())
    }
}

/// Laisse `play` dessiner ses propres objets, sans colonnes, puis renvoie les pixels de la dernière frame. `upload_budget` : ce que chaque frame peut
/// envoyer au GPU, en octets.
#[allow(dead_code)]
pub fn draw_textured_objects(size: (u32, u32), upload_budget: u64, play: impl FnOnce(&Assets, &mut dyn FnMut(&[ObjectView]) -> Result<(), CoreError>) -> Result<(), CoreError>) -> Result<Option<Vec<[u8; 4]>>, CoreError> {
    draw_textured_views(size, upload_budget, |assets, draw| play(assets, &mut |objects| draw(&SceneView { objects: objects.to_vec(), ..Default::default() })))
}

/// Comme [`draw_textured_objects`], avec des vues entières.
#[allow(dead_code)]
pub fn draw_textured_views(size: (u32, u32), upload_budget: u64, play: impl FnOnce(&Assets, &mut dyn FnMut(&SceneView) -> Result<(), CoreError>) -> Result<(), CoreError>) -> Result<Option<Vec<[u8; 4]>>, CoreError> {
    let device = DeviceDescription { prefer_draw_indirect: true, use_bindless_descriptor: true, ..Default::default() };
    let create = |context: &RenderContext, updates: AssetUpdates, picture: Picture| TextureRenderer::new(context, updates, picture, "texture.frag.spv");
    draw_views_with_budget(device, size, upload_budget, create, play)
}

/// Dessine une frame avec un matériau par colonne.
pub type Draw<'a> = &'a mut dyn FnMut([Handle<Material>; COLUMNS as usize]) -> Result<(), CoreError>;

/// Laisse `play` dessiner autant de frames qu'il veut, puis renvoie les deux lignes de la dernière. `fragment_shader` choisit ce qu'elles montrent :
/// `texture.frag.spv` la couleur du matériau, et `surface.frag.spv` ses autres textures.
#[allow(dead_code)]
pub fn rows_after(fragment_shader: &'static str, play: impl FnOnce(&Assets, Draw) -> Result<(), CoreError>) -> Result<Option<Vec<[u8; 4]>>, CoreError> {
    let device = DeviceDescription { prefer_draw_indirect: true, use_bindless_descriptor: true, ..Default::default() };
    draw_picture(
        device,
        (COLUMNS * SIDE, SIDE),
        move |context, updates, picture| TextureRenderer::new(context, updates, picture, fragment_shader),
        |assets, draw| {
            let meshes = (0..COLUMNS).map(|index| assets.meshes.add(column(index))).collect::<Result<Vec<_>, _>>()?;
            play(assets, &mut |materials| {
                let objects: Vec<_> = meshes.iter().zip(materials).map(|(&mesh, material)| ObjectView::new(Mat4::IDENTITY, mesh, material)).collect();
                draw(&objects)
            })
        },
    )
}
