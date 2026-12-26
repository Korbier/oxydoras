//! Exemple : dessiner des objets de formes différentes en un seul appel, `GpuMeshes::draw`.
//!
//! Il en fait une seule commande indirecte quand le GPU le permet, et une commande par mesh sinon. Le test dessine la même scène des deux
//! façons et compare les images, pixel par pixel.

mod common;
#[path = "common/picture.rs"]
mod picture;

use std::path::Path;

use oxydoras_core::asset::MeshUpdates;
use oxydoras_core::error::{CoreError, GameError};
use oxydoras_core::glam::{Mat4, Vec2, Vec3};
use oxydoras_core::mesh::{Mesh, Vertex};
use oxydoras_core::render::{GpuMeshes, RenderContext, RenderFrame, Renderer};
use oxydoras_core::scene::ObjectView;
use oxydoras_vulkan::toolkit::context::device::DeviceDescription;
use oxydoras_vulkan::toolkit::pipeline::pipeline_layout::{PipelineLayout, PipelineLayoutDescription};
use oxydoras_vulkan::toolkit::pipeline::{Pipeline, PipelineDescription};
use oxydoras_vulkan::toolkit::vk::{VkFormat, VkShaderStageFlags, VkVertexInputAttributeDescription, VkVertexInputBindingDescription, VkVertexInputRate};
use picture::{FORMAT, Picture, draw_picture};

/// Une position et une couleur. Partagés avec les tests d'`oxydoras-vulkan`.
const SHADERS: [(&str, VkShaderStageFlags); 2] = [
    (concat!(env!("CARGO_MANIFEST_DIR"), "/../oxydoras-vulkan/tests/shaders/triangle.vert.spv"), VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT),
    (concat!(env!("CARGO_MANIFEST_DIR"), "/../oxydoras-vulkan/tests/shaders/triangle.frag.spv"), VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT),
];

/// Une colonne d'un pixel par mesh.
const COLUMNS: u32 = 64;

/// Un rectangle dans une seule colonne de l'image. Chacun a un nombre de sommets différent, pour que leurs places ne se ressemblent pas.
fn column(index: u32) -> Mesh {
    let x = |column: u32| column as f32 / COLUMNS as f32 * 2.0 - 1.0;
    let vertex = |x, y| Vertex { position: Vec3::new(x, y, 0.0), normal: Vec3::Z, uv: Vec2::ZERO };
    let mut vertices = vec![vertex(x(index), -1.0), vertex(x(index + 1), -1.0), vertex(x(index + 1), 1.0), vertex(x(index), 1.0)];
    vertices.resize(4 + index as usize, vertex(0.0, 0.0));
    Mesh { vertices, indices: vec![0, 1, 2, 2, 3, 0, 0, 2, 1, 2, 0, 3] } // visible des deux côtés
}

/// Une couleur différente pour chaque objet.
fn color(index: u32) -> [u8; 4] {
    [index as u8 * 3 + 10, 200 - index as u8 * 2, 50, 255]
}

struct ColumnsRenderer {
    meshes: GpuMeshes,
    _layout: PipelineLayout,
    pipeline: Pipeline,
    picture: Picture,
}

impl ColumnsRenderer {
    fn new(context: &RenderContext, updates: MeshUpdates, picture: Picture) -> Result<Self, GameError> {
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
        Ok(Self { meshes: GpuMeshes::new(context, updates)?, _layout: layout, pipeline, picture })
    }
}

impl Renderer for ColumnsRenderer {
    fn render(&mut self, frame: &RenderFrame) -> Result<(), GameError> {
        self.meshes.update(frame)?;
        let objects = &frame.view.objects;
        let colors: Vec<Vec3> = objects.iter().map(|object| object.color).collect();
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

/// Une colonne sur huit a perdu son mesh. Une autre sur huit est dessinée deux fois de suite, et la dernière couleur gagne.
fn draw_columns(device: DeviceDescription) -> Result<Option<Vec<[u8; 4]>>, CoreError> {
    draw_picture(device, (COLUMNS, 1), ColumnsRenderer::new, |meshes, draw| {
        let mut objects = Vec::new();
        let mut removed = Vec::new();
        // L'ordre des objets n'est pas celui des meshes.
        for index in 0..COLUMNS {
            let mesh = meshes.add(column(index))?;
            let [r, g, b, _] = color(index).map(|value| f32::from(value) / 255.0);
            let object = ObjectView { world_from_object: Mat4::IDENTITY, mesh, color: Vec3::new(r, g, b) };
            if index % 8 == 5 {
                objects.insert(0, object);
                objects.insert(0, ObjectView { color: Vec3::ONE, ..object });
            } else {
                objects.insert(0, object);
            }
            if index % 8 == 3 {
                removed.push(mesh);
            }
        }
        draw(&objects)?;
        for mesh in removed {
            meshes.remove(mesh);
        }
        draw(&objects)
    })
}

#[test]
fn draws_the_same_picture_with_and_without_indirect_draws() -> Result<(), CoreError> {
    let Some(direct) = draw_columns(DeviceDescription::default())? else { return Ok(()) };
    let expected: Vec<_> = (0..COLUMNS).map(|index| if index % 8 == 3 { [0; 4] } else { color(index) }).collect();
    assert_eq!(direct, expected);

    // Si le GPU ne sait pas dessiner en indirect, `prefer_draw_indirect` ne change rien, et la comparaison non plus.
    assert_eq!(draw_columns(DeviceDescription { prefer_draw_indirect: true, ..Default::default() })?, Some(direct));
    Ok(())
}
