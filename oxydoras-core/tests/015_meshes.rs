//! Exemple : donner des meshes au rendu, et en changer en cours de jeu.
//!
//! Le jeu dépose ses meshes dans `Meshes` et ne garde que des handles. Dans le `Renderer`, `GpuMeshes` les range tous dans les deux mêmes
//! buffers. Le test relit une image pour vérifier que chaque handle dessine bien son mesh.

mod common;

use std::path::Path;
use std::rc::Rc;

use common::vulkan::{copy_image_to_buffer, load_vulkan};
use common::{assert_no_validation_message, create_context};
use oxydoras_core::asset::{MeshUpdates, Meshes};
use oxydoras_core::error::{CoreError, GameError};
use oxydoras_core::glam::{Mat4, Vec2, Vec3};
use oxydoras_core::mesh::{Mesh, Shape, Vertex};
use oxydoras_core::render::{GpuMeshes, Presenter, PresenterDescription, RenderContext, RenderFrame, Renderer};
use oxydoras_core::scene::{ObjectView, SceneView};
use oxydoras_vulkan::errors::vk_error::VkError;
use oxydoras_vulkan::toolkit::buffer::{Buffer, BufferDescription};
use oxydoras_vulkan::toolkit::image::{Image, ImageDescription};
use oxydoras_vulkan::toolkit::memory::MemoryAccess;
use oxydoras_vulkan::toolkit::pipeline::pipeline_layout::{PipelineLayout, PipelineLayoutDescription};
use oxydoras_vulkan::toolkit::pipeline::{Pipeline, PipelineDescription};
use oxydoras_vulkan::toolkit::vk::{
    VkAccessFlags, VkBufferImageCopy, VkBufferUsageFlags, VkExtent2D, VkExtent3D, VkFormat, VkHandle, VkImageAspectFlags, VkImageLayout, VkImageSubresourceLayers, VkImageUsageFlags, VkPipelineStageFlags, VkPushConstantRange,
    VkRenderingAttachmentInfo, VkShaderStageFlags, VkVertexInputAttributeDescription, VkVertexInputBindingDescription, VkVertexInputRate, VkVulkan,
};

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
/// Une couleur et une profondeur en push constants. Partagés avec les tests d'`oxydoras-vulkan`.
const SHADERS: [(&str, VkShaderStageFlags); 2] = [
    (concat!(env!("CARGO_MANIFEST_DIR"), "/../oxydoras-vulkan/tests/shaders/depth.vert.spv"), VERTEX),
    (concat!(env!("CARGO_MANIFEST_DIR"), "/../oxydoras-vulkan/tests/shaders/triangle.frag.spv"), VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT),
];
const FORMAT: VkFormat = VkFormat::VK_FORMAT_R8G8B8A8_UNORM;
const WIDTH: u32 = 40;
const HEIGHT: u32 = 8;

const RED: Vec3 = Vec3::X;
const GREEN: Vec3 = Vec3::Y;
const BLUE: Vec3 = Vec3::Z;
const NOTHING: Vec3 = Vec3::ZERO;

/// Un rectangle qui remplit une des quatre colonnes de l'image, deux sommets en haut et deux en bas. `padding` ajoute des sommets inutiles,
/// pour peser plus lourd.
fn column(index: u32, padding: usize) -> Mesh {
    let left = index as f32 / 2.0 - 1.0;
    let vertex = |x, y| Vertex { position: Vec3::new(x, y, 0.0), normal: Vec3::Z, uv: Vec2::ZERO };
    let mut vertices = vec![vertex(left, -1.0), vertex(left + 0.5, -1.0), vertex(left + 0.5, 1.0), vertex(left, 1.0)];
    vertices.resize(4 + padding, vertex(0.0, 0.0));
    Mesh { vertices, indices: vec![0, 1, 2, 2, 3, 0, 0, 2, 1, 2, 0, 3] } // visible des deux côtés
}

struct MeshRenderer {
    // Pour relire l'image, avec une fonction que toolkit n'a pas.
    vulkan: VkVulkan,
    instance: VkHandle,

    meshes: GpuMeshes,
    layout: PipelineLayout,
    pipeline: Pipeline,
    color: Image,
    result: Rc<Buffer>,
}

impl MeshRenderer {
    fn new(context: &RenderContext, updates: MeshUpdates, instance: VkHandle, result: Rc<Buffer>) -> Result<Self, VkError> {
        let range = VkPushConstantRange { stage_flags: VERTEX, offset: 0, size: size_of::<[f32; 4]>() as u32 };
        let layout = PipelineLayout::new(context.device, &PipelineLayoutDescription { set_layouts: &[], push_constant_ranges: &[range] })?;
        let description = PipelineDescription {
            shaders: &SHADERS.map(|(path, stage)| (Path::new(path), stage)),
            vertex_input_binding_description: &[VkVertexInputBindingDescription { binding: 0, stride: size_of::<Vertex>() as u32, input_rate: VkVertexInputRate::VK_VERTEX_INPUT_RATE_VERTEX }],
            // Le shader ne lit que x et y, au début du sommet.
            vertex_input_attribute_description: &[VkVertexInputAttributeDescription::new(0, 0, VkFormat::VK_FORMAT_R32G32_SFLOAT, 0)],
            rendering_color_attachment_formats: &[FORMAT],
            ..Default::default()
        };
        let pipeline = Pipeline::new(context.device, &layout, &description)?;
        let usage = VkImageUsageFlags::VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT | VkImageUsageFlags::VK_IMAGE_USAGE_TRANSFER_SRC_BIT;
        let color = Image::new(context.device, &ImageDescription { format: FORMAT, extent: VkExtent3D::from(VkExtent2D::new(WIDTH, HEIGHT)), usage, ..Default::default() }, MemoryAccess::Gpu)?;
        Ok(Self { vulkan: load_vulkan(), instance, meshes: GpuMeshes::new(context, updates)?, layout, pipeline, color, result })
    }
}

impl Renderer for MeshRenderer {
    fn render(&mut self, frame: &RenderFrame) -> Result<(), GameError> {
        let RenderFrame { commands, size, .. } = frame;
        self.meshes.update(frame)?;

        commands.transition_image_layout(&self.color, VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL);
        commands.begin_rendering(size, None, &[VkRenderingAttachmentInfo::color(self.color.image_view()?.handle(), [0.0; 4])]);
        commands.set_viewport_and_scissor(size);
        commands.bind_graphic_pipeline(&self.pipeline);
        // Une seule fois, pour tous les meshes.
        self.meshes.bind(commands);
        for object in &frame.view.objects {
            if let Some(range) = self.meshes.range(object.mesh) {
                commands.push_constants(&self.layout, VERTEX, 0, &object.color.extend(0.5).to_array());
                commands.draw_indexed(range.index_count, 1, range.first_index, range.vertex_offset, 0);
            }
        }
        commands.end_rendering();

        commands.transition_image_layout(&self.color, VkImageLayout::VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL);
        let region = VkBufferImageCopy {
            image_subresource: VkImageSubresourceLayers { aspect_mask: VkImageAspectFlags::VK_IMAGE_ASPECT_COLOR_BIT, layer_count: 1, ..Default::default() },
            image_extent: VkExtent3D::from(*size),
            ..Default::default()
        };
        copy_image_to_buffer(&self.vulkan, &self.instance, &commands.handle(), self.color.handle(), self.result.handle(), &region);
        let copied = (VkPipelineStageFlags::VK_PIPELINE_STAGE_TRANSFER_BIT, VkAccessFlags::VK_ACCESS_TRANSFER_WRITE_BIT);
        let next = (copied.0 | VkPipelineStageFlags::VK_PIPELINE_STAGE_HOST_BIT, copied.1 | VkAccessFlags::VK_ACCESS_HOST_READ_BIT);
        commands.buffer_barrier(&self.result, copied, next);
        Ok(())
    }
}

/// Laisse `play` dessiner autant de frames qu'il veut, puis renvoie la couleur des quatre colonnes de la dernière.
fn columns_after(play: impl FnOnce(&Meshes, &mut dyn FnMut(&[ObjectView]) -> Result<(), CoreError>) -> Result<(), CoreError>) -> Result<Option<[Vec3; 4]>, CoreError> {
    let Some(context) = create_context()? else { return Ok(None) };
    let instance = context.instance().raw().handle();
    let mut result = Buffer::new(context.device(), &BufferDescription::new(u64::from(WIDTH * HEIGHT * 4), VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_DST_BIT), MemoryAccess::CpuRead)?;
    result.map()?;
    let result = Rc::new(result);
    let destination = result.clone();

    let (meshes, updates) = Meshes::new();
    let description = PresenterDescription { width: WIDTH, height: HEIGHT, vsync: true, frames_in_flight: 2 };
    let mut presenter = Presenter::new(context, &description, Box::new(move |context| Ok(Box::new(MeshRenderer::new(context, updates, instance, destination)?))))?;
    play(&meshes, &mut |objects| presenter.draw(WIDTH, HEIGHT, &SceneView { objects: objects.to_vec(), ..Default::default() }))?;
    drop(presenter); // attend le GPU
    assert_no_validation_message();

    let pixels = result.read()?;
    let pixels = pixels.as_chunks::<4>().0;
    Ok(Some([0, 1, 2, 3].map(|column| {
        let [r, g, b, _] = pixels[(HEIGHT / 2 * WIDTH + column * WIDTH / 4 + WIDTH / 8) as usize];
        Vec3::new(r.into(), g.into(), b.into()) / 255.0
    })))
}

fn object(mesh: oxydoras_core::asset::Handle<Mesh>, color: Vec3) -> ObjectView {
    ObjectView { world_from_object: Mat4::IDENTITY, mesh, color }
}

#[test]
fn every_handle_draws_its_own_mesh() -> Result<(), CoreError> {
    let columns = columns_after(|meshes, draw| {
        let [first, second, third] = [0, 1, 2].map(|index| meshes.add(column(index, 0)));
        // L'ordre des objets ne suit pas celui des meshes.
        let objects = [object(third?, BLUE), object(first?, RED), object(second?, GREEN)];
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
        let kept = object(meshes.add(column(0, 0))?, RED);
        let mut current = object(meshes.add(column(1, 0))?, GREEN);
        draw(&[kept, current])?;
        for index in [2, 1, 3] {
            meshes.remove(current.mesh);
            let removed = current;
            current = object(meshes.add(column(index, 0))?, GREEN);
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
        let mut objects = vec![object(meshes.add(column(0, 0))?, RED)];
        draw(&objects)?;
        for (index, color) in [(1, GREEN), (2, BLUE), (3, RED)] {
            objects.push(object(meshes.add(column(index, 100_000 * index as usize))?, color));
            draw(&objects)?;
        }
        draw(&objects)
    })?;
    if let Some(columns) = columns {
        assert_eq!(columns, [RED, GREEN, BLUE, RED]);
    }
    Ok(())
}
