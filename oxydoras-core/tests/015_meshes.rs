//! Exemple : donner des meshes au rendu, et en changer en cours de jeu.
//!
//! Le jeu dépose ses meshes dans `Meshes` et ne garde que des handles. Dans le `Renderer`, `GpuMeshes` les range tous dans les deux mêmes
//! buffers. Le test relit une image pour vérifier que chaque handle dessine bien son mesh.

mod common;
#[path = "common/picture.rs"]
mod picture;

use std::mem::offset_of;
use std::path::Path;

use oxydoras_core::rendering::asset::{AssetUpdates, Handle, Materials, Meshes};
use oxydoras_core::error::{CoreError, GameError};
use oxydoras_core::glam::{Mat4, Vec2, Vec3};
use oxydoras_core::rendering::mesh::{Mesh, Shape, Vertex};
use oxydoras_core::rendering::{GpuMeshes, RenderContext, RenderFrame, Renderer};
use oxydoras_core::scene::ObjectView;
use oxydoras_ext_vulkan::toolkit::context::device::DeviceDescription;
use oxydoras_ext_vulkan::toolkit::pipeline::pipeline_layout::{PipelineLayout, PipelineLayoutDescription};
use oxydoras_ext_vulkan::toolkit::pipeline::{Pipeline, PipelineDescription};
use oxydoras_ext_vulkan::toolkit::vk::{VkFormat, VkShaderStageFlags, VkVertexInputAttributeDescription, VkVertexInputBindingDescription, VkVertexInputRate};
use picture::{FORMAT, Picture, draw_picture};

#[test]
fn refuses_a_mesh_the_gpu_cannot_draw() {
    let (meshes, _updates) = Meshes::new();
    let reason = |change: fn(&mut Mesh)| {
        let mut mesh = Mesh::square();
        change(&mut mesh);
        meshes.add(mesh).unwrap_err().to_string()
    };
    assert_eq!(reason(|mesh| mesh.indices[4] = 4), "[Mesh] mesh refusé : l'indice 4 dépasse les 4 sommets, numérotés à partir de 0");
    assert_eq!(reason(|mesh| mesh.indices.truncate(5)), "[Mesh] mesh refusé : 5 indices : il en faut trois par triangle");
    assert_eq!(reason(|mesh| mesh.indices.clear()), "[Mesh] mesh refusé : aucun triangle");
}

#[test]
fn a_handle_designates_one_mesh_forever() -> Result<(), CoreError> {
    let (meshes, _updates) = Meshes::new();
    let cube = meshes.shape(Shape::Cube);
    assert_eq!(meshes.clone().shape(Shape::Cube), cube, "une forme n'est envoyée qu'une fois, clones compris");
    assert_ne!(meshes.add(Mesh::cube())?, cube);
    assert_eq!(format!("{cube:?}"), "Mesh#0");

    meshes.remove(cube);
    assert_ne!(meshes.shape(Shape::Cube), cube, "le numéro d'un mesh enlevé ne ressert pas");
    Ok(())
}

/// Un thread de chargement pourra remplir `Meshes` pendant que le jeu tourne.
#[test]
fn can_be_shared_between_threads() {
    fn check<T: Send + Sync + 'static>() {}
    check::<Meshes>();
}

const VERTEX: VkShaderStageFlags = VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT;
/// Une position et une couleur. Partagés avec les tests d'`oxydoras-ext-vulkan`.
const SHADERS: [(&str, VkShaderStageFlags); 2] = [
    (concat!(env!("CARGO_MANIFEST_DIR"), "/../oxydoras-ext-vulkan/tests/shaders/triangle.vert.spv"), VERTEX),
    (concat!(env!("CARGO_MANIFEST_DIR"), "/../oxydoras-ext-vulkan/tests/shaders/triangle.frag.spv"), VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT),
];
const WIDTH: u32 = 40;
const HEIGHT: u32 = 8;

const RED: Vec3 = Vec3::X;
const GREEN: Vec3 = Vec3::Y;
const BLUE: Vec3 = Vec3::Z;
const NOTHING: Vec3 = Vec3::ZERO;

/// Un rectangle qui remplit une des quatre colonnes de l'image, deux sommets en haut et deux en bas. `padding` ajoute des sommets inutiles,
/// pour peser plus lourd. Le shader affiche la normale comme une couleur : chaque mesh a ainsi la sienne.
fn column(index: u32, color: Vec3, padding: usize) -> Mesh {
    let left = index as f32 / 2.0 - 1.0;
    let vertex = |x, y| Vertex { position: Vec3::new(x, y, 0.0), normal: color, uv: Vec2::ZERO, ..Default::default() };
    let mut vertices = vec![vertex(left, -1.0), vertex(left + 0.5, -1.0), vertex(left + 0.5, 1.0), vertex(left, 1.0)];
    vertices.resize(4 + padding, vertex(0.0, 0.0));
    Mesh { vertices, indices: vec![0, 1, 2, 2, 3, 0, 0, 2, 1, 2, 0, 3] } // visible des deux côtés
}

struct MeshRenderer {
    meshes: GpuMeshes,
    _layout: PipelineLayout,
    pipeline: Pipeline,
    picture: Picture,
}

impl MeshRenderer {
    fn new(context: &RenderContext, updates: AssetUpdates, picture: Picture) -> Result<Self, GameError> {
        let layout = PipelineLayout::new(context.device, &PipelineLayoutDescription { set_layouts: &[], push_constant_ranges: &[] })?;
        let description = PipelineDescription {
            shaders: &SHADERS.map(|(path, stage)| (Path::new(path), stage)),
            vertex_input_binding_description: &[VkVertexInputBindingDescription { binding: 0, stride: size_of::<Vertex>() as u32, input_rate: VkVertexInputRate::VK_VERTEX_INPUT_RATE_VERTEX }],
            // De la position, le shader ne lit que x et y.
            vertex_input_attribute_description: &[
                VkVertexInputAttributeDescription::new(0, 0, VkFormat::VK_FORMAT_R32G32_SFLOAT, offset_of!(Vertex, position) as u32),
                VkVertexInputAttributeDescription::new(0, 1, VkFormat::VK_FORMAT_R32G32B32_SFLOAT, offset_of!(Vertex, normal) as u32),
            ],
            rendering_color_attachment_formats: &[FORMAT],
            ..Default::default()
        };
        let pipeline = Pipeline::new(context.device, &layout, &description)?;
        Ok(Self { meshes: GpuMeshes::new(context, updates.meshes)?, _layout: layout, pipeline, picture })
    }
}

impl Renderer for MeshRenderer {
    fn render(&mut self, frame: &RenderFrame) -> Result<(), GameError> {
        let commands = frame.commands;
        self.meshes.update(frame)?;

        self.picture.begin(frame)?;
        commands.bind_graphic_pipeline(&self.pipeline);
        // Une seule fois, pour tous les meshes.
        self.meshes.bind(commands);
        for object in &frame.view.objects {
            if let Some(range) = self.meshes.range(object.mesh) {
                commands.draw_indexed(range.index_count, 1, range.first_index, range.vertex_offset, 0);
            }
        }
        self.picture.end(frame);
        Ok(())
    }
}

/// Laisse `play` dessiner autant de frames qu'il veut, puis renvoie la couleur des quatre colonnes de la dernière.
fn columns_after(play: impl FnOnce(&Meshes, &mut dyn FnMut(&[ObjectView]) -> Result<(), CoreError>) -> Result<(), CoreError>) -> Result<Option<[Vec3; 4]>, CoreError> {
    let Some(pixels) = draw_picture(DeviceDescription::default(), (WIDTH, HEIGHT), MeshRenderer::new, |assets, draw| play(&assets.meshes, draw))? else {
        return Ok(None);
    };
    Ok(Some([0, 1, 2, 3].map(|column| {
        let [r, g, b, _] = pixels[(HEIGHT / 2 * WIDTH + column * WIDTH / 4 + WIDTH / 8) as usize];
        Vec3::new(r.into(), g.into(), b.into()) / 255.0
    })))
}

/// Ces tests ne regardent pas le matériau.
fn object(mesh: Handle<Mesh>) -> ObjectView {
    ObjectView { world_from_object: Mat4::IDENTITY, mesh, material: Materials::new().0.color(Vec3::ONE) }
}

#[test]
fn every_handle_draws_its_own_mesh() -> Result<(), CoreError> {
    let columns = columns_after(|meshes, draw| {
        let [first, second, third] = [(0, RED), (1, GREEN), (2, BLUE)].map(|(index, color)| meshes.add(column(index, color, 0)));
        // L'ordre des objets ne suit pas celui des meshes.
        let objects = [object(third?), object(first?), object(second?)];
        draw(&objects)
    })?;
    if let Some(columns) = columns {
        assert_eq!(columns, [RED, GREEN, BLUE, NOTHING]);
    }
    Ok(())
}

/// La place d'un mesh enlevé sert au suivant, pendant que le GPU dessine encore les frames précédentes.
#[test]
fn replaces_a_mesh_while_the_gpu_is_drawing() -> Result<(), CoreError> {
    let columns = columns_after(|meshes, draw| {
        let kept = object(meshes.add(column(0, RED, 0))?);
        let mut current = object(meshes.add(column(1, GREEN, 0))?);
        draw(&[kept, current])?;
        for index in [2, 1, 3] {
            meshes.remove(current.mesh);
            let removed = current;
            current = object(meshes.add(column(index, GREEN, 0))?);
            draw(&[kept, current, removed])?; // un objet dont le mesh n'existe plus n'est pas dessiné
        }
        Ok(())
    })?;
    if let Some(columns) = columns {
        assert_eq!(columns, [RED, NOTHING, NOTHING, GREEN]);
    }
    Ok(())
}

/// Quand les buffers sont trop petits, de plus grands prennent leur place, avec le même contenu.
#[test]
fn keeps_the_meshes_when_the_buffers_grow() -> Result<(), CoreError> {
    let columns = columns_after(|meshes, draw| {
        let mut objects = vec![object(meshes.add(column(0, RED, 0))?)];
        draw(&objects)?;
        for (index, color) in [(1, GREEN), (2, BLUE), (3, RED)] {
            objects.push(object(meshes.add(column(index, color, 100_000 * index as usize))?));
            draw(&objects)?;
        }
        draw(&objects)
    })?;
    if let Some(columns) = columns {
        assert_eq!(columns, [RED, GREEN, BLUE, RED]);
    }
    Ok(())
}
