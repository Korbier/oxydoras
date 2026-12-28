//! Exemple : dessiner des objets de formes différentes en un seul appel, `GpuMeshes::draw`.
//!
//! Il en fait une seule commande indirecte quand le GPU le permet, et une commande par mesh sinon. Le test dessine la même scène des deux
//! façons et compare les images, pixel par pixel.

mod common;
#[path = "common/picture.rs"]
mod picture;

use std::path::Path;

use oxydoras_core::rendering::asset::{AssetUpdates, Materials};
use oxydoras_core::error::{CoreError, GameError};
use oxydoras_core::glam::{Mat4, Vec2, Vec3};
use oxydoras_core::rendering::mesh::{Mesh, Vertex};
use oxydoras_core::rendering::{GpuMeshes, RenderContext, RenderFrame, Renderer};
use oxydoras_core::scene::ObjectView;
use oxydoras_ext_vulkan::toolkit::context::device::DeviceDescription;
use oxydoras_ext_vulkan::toolkit::pipeline::pipeline_layout::{PipelineLayout, PipelineLayoutDescription};
use oxydoras_ext_vulkan::toolkit::pipeline::{Pipeline, PipelineDescription};
use oxydoras_ext_vulkan::toolkit::vk::{VkFormat, VkShaderStageFlags, VkVertexInputAttributeDescription, VkVertexInputBindingDescription, VkVertexInputRate};
use picture::{FORMAT, Picture, draw_picture};

/// Une position et une couleur. Partagés avec les tests d'`oxydoras-ext-vulkan`.
const SHADERS: [(&str, VkShaderStageFlags); 2] = [
    (concat!(env!("CARGO_MANIFEST_DIR"), "/../oxydoras-ext-vulkan/tests/shaders/triangle.vert.spv"), VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT),
    (concat!(env!("CARGO_MANIFEST_DIR"), "/../oxydoras-ext-vulkan/tests/shaders/triangle.frag.spv"), VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT),
];

/// Une colonne d'un pixel par mesh.
const COLUMNS: u32 = 64;

/// Un rectangle dans une seule colonne de l'image. Chacun a un nombre de sommets différent, pour que leurs places ne se ressemblent pas.
fn column(index: u32) -> Mesh {
    let x = |column: u32| column as f32 / COLUMNS as f32 * 2.0 - 1.0;
    let vertex = |x, y| Vertex { position: Vec3::new(x, y, 0.0), normal: Vec3::Z, uv: Vec2::ZERO, ..Default::default() };
    let mut vertices = vec![vertex(x(index), -1.0), vertex(x(index + 1), -1.0), vertex(x(index + 1), 1.0), vertex(x(index), 1.0)];
    vertices.resize(4 + index as usize, vertex(0.0, 0.0));
    Mesh { vertices, indices: vec![0, 1, 2, 2, 3, 0, 0, 2, 1, 2, 0, 3] } // visible des deux côtés
}

/// Une couleur différente pour chaque objet, selon son numéro.
fn color(object: usize) -> [u8; 4] {
    [object as u8 * 3 + 10, 200 - object as u8 * 2, 50, 255]
}

/// La colonne de chaque objet, dans l'ordre du dessin : pas celui des meshes. Une sur huit est dessinée deux fois de suite, et la deuxième
/// couleur gagne.
fn objects() -> impl Iterator<Item = u32> {
    (0..COLUMNS).rev().flat_map(|column| std::iter::repeat_n(column, if column % 8 == 5 { 2 } else { 1 }))
}

/// Une colonne sur huit perd son mesh en cours de route.
fn is_removed(column: u32) -> bool {
    column % 8 == 3
}

struct ColumnsRenderer {
    meshes: GpuMeshes,
    _layout: PipelineLayout,
    pipeline: Pipeline,
    picture: Picture,
}

impl ColumnsRenderer {
    fn new(context: &RenderContext, updates: AssetUpdates, picture: Picture) -> Result<Self, GameError> {
        let layout = PipelineLayout::new(context.device, &PipelineLayoutDescription { set_layouts: &[], push_constant_ranges: &[] })?;
        let description = PipelineDescription {
            shaders: &SHADERS.map(|(path, stage)| (Path::new(path), stage)),
            vertex_input_binding_description: &[
                VkVertexInputBindingDescription { binding: 0, stride: size_of::<Vertex>() as u32, input_rate: VkVertexInputRate::VK_VERTEX_INPUT_RATE_VERTEX },
                // Une couleur par objet : le GPU la choisit avec le même numéro que `gl_InstanceIndex`.
                VkVertexInputBindingDescription { binding: 1, stride: size_of::<Vec3>() as u32, input_rate: VkVertexInputRate::VK_VERTEX_INPUT_RATE_INSTANCE },
            ],
            vertex_input_attribute_description: &[VkVertexInputAttributeDescription::new(0, 0, VkFormat::VK_FORMAT_R32G32_SFLOAT, 0), VkVertexInputAttributeDescription::new(1, 1, VkFormat::VK_FORMAT_R32G32B32_SFLOAT, 0)],
            rendering_color_attachment_formats: &[FORMAT],
            ..Default::default()
        };
        let pipeline = Pipeline::new(context.device, &layout, &description)?;
        Ok(Self { meshes: GpuMeshes::new(context, updates.meshes)?, _layout: layout, pipeline, picture })
    }
}

impl Renderer for ColumnsRenderer {
    fn render(&mut self, frame: &RenderFrame) -> Result<(), GameError> {
        self.meshes.update(frame)?;
        let objects = &frame.view.objects;
        let colors: Vec<Vec3> = (0..objects.len()).map(|object| Vec3::from_slice(&color(object).map(|value| f32::from(value) / 255.0))).collect();
        let colors = frame.arena.push(&colors)?;

        self.picture.begin(frame)?;
        frame.commands.bind_graphic_pipeline(&self.pipeline);
        frame.commands.bind_vertex_buffers(1, &[(colors.buffer, colors.offset)]);
        // En deux fois, comme avec deux pipelines : la deuxième liste reprend la numérotation là où la première s'arrête.
        let (first, second) = objects.split_at(objects.len() / 3);
        self.meshes.draw(frame, 0, first.iter().map(|object| object.mesh))?;
        self.meshes.draw(frame, first.len() as u32, second.iter().map(|object| object.mesh))?;
        self.meshes.draw(frame, 0, [])?;
        self.picture.end(frame);
        Ok(())
    }
}

fn draw_columns(device: DeviceDescription) -> Result<Option<Vec<[u8; 4]>>, CoreError> {
    draw_picture(device, (COLUMNS, 1), ColumnsRenderer::new, |assets, draw| {
        let meshes = (0..COLUMNS).map(|index| assets.meshes.add(column(index))).collect::<Result<Vec<_>, _>>()?;
        let material = Materials::new().0.color(Vec3::ONE); // pas utilisé ici
        let views: Vec<_> = objects().map(|column| ObjectView { world_from_object: Mat4::IDENTITY, mesh: meshes[column as usize], material }).collect();
        draw(&views)?;
        for column in (0..COLUMNS).filter(|column| is_removed(*column)) {
            assets.meshes.remove(meshes[column as usize]);
        }
        draw(&views)
    })
}

#[test]
fn draws_the_same_picture_with_and_without_indirect_draws() -> Result<(), CoreError> {
    let Some(direct) = draw_columns(DeviceDescription::default())? else { return Ok(()) };
    let mut expected = vec![[0; 4]; COLUMNS as usize];
    for (object, column) in objects().enumerate().filter(|(_, column)| !is_removed(*column)) {
        expected[column as usize] = color(object);
    }
    assert_eq!(direct, expected);

    // Si le GPU ne sait pas dessiner en indirect, `prefer_draw_indirect` ne change rien, et la comparaison non plus.
    assert_eq!(draw_columns(DeviceDescription { prefer_draw_indirect: true, ..Default::default() })?, Some(direct));
    Ok(())
}
