//! Exemple : donner des matériaux au rendu, les partager entre des objets, et les changer en cours de jeu.
//!
//! Comme les meshes, ils passent par une file. Dans le `Renderer`, `GpuMaterials` les range dans un seul buffer, et le shader y cherche celui
//! de chaque objet. Le test relit une image pour vérifier chaque champ.

mod common;
#[path = "common/picture.rs"]
mod picture;

use std::path::Path;

use oxydoras_core::rendering::asset::{AssetUpdates, Handle, Material, Materials, Transparency};
use oxydoras_core::error::{CoreError, GameError};
use oxydoras_core::glam::{Mat4, Vec2, Vec3};
use oxydoras_core::rendering::mesh::{Mesh, Vertex};
use oxydoras_core::rendering::{GpuMaterials, GpuMeshes, GpuTextures, RenderContext, RenderFrame, Renderer};
use oxydoras_core::scene::ObjectView;
use oxydoras_ext_vulkan::toolkit::context::device::DeviceDescription;
use oxydoras_ext_vulkan::toolkit::descriptor_set::DescriptorSet;
use oxydoras_ext_vulkan::toolkit::descriptor_set::descriptor_pool::{DescriptorPool, DescriptorPoolDescription};
use oxydoras_ext_vulkan::toolkit::descriptor_set::descriptor_set_layout::DescriptorSetLayout;
use oxydoras_ext_vulkan::toolkit::pipeline::pipeline_layout::{PipelineLayout, PipelineLayoutDescription};
use oxydoras_ext_vulkan::toolkit::pipeline::{Pipeline, PipelineDescription};
use oxydoras_ext_vulkan::toolkit::vk::{VkDescriptorSetLayoutBinding, VkDescriptorType, VkFormat, VkShaderStageFlags, VkVertexInputAttributeDescription, VkVertexInputBindingDescription, VkVertexInputRate};
use picture::{FORMAT, Picture, draw_picture};

#[test]
fn a_color_is_a_shared_material() {
    let (materials, _updates) = Materials::new();
    let red = materials.color(Vec3::X);
    assert_eq!(materials.clone().color(Vec3::X), red, "la même couleur, le même matériau, clones compris");
    assert_ne!(materials.color(Vec3::Y), red);
    assert_ne!(materials.add(Material::color(Vec3::X)), red, "`add` crée toujours un nouveau matériau");

    // `shared` fait de même pour un matériau complet.
    let gold = Material { base_color: Vec3::new(1.0, 0.7, 0.3), metallic: 1.0, ..Default::default() };
    assert_eq!(materials.shared(gold), materials.shared(gold));
    assert_ne!(materials.shared(gold), materials.shared(Material { roughness: 0.1, ..gold }));
    assert_eq!(materials.shared(Material::color(Vec3::X)), red);
    let glass = |opacity| materials.shared(Material { transparency: Transparency::Blended { opacity }, ..gold });
    assert!(glass(0.5) == glass(0.5) && glass(0.5) != glass(0.4));
    assert_ne!(materials.shared(Material { double_sided: true, ..gold }), materials.shared(gold));

    // Repeindre ce matériau ne doit pas changer ce que « rouge » veut dire pour la suite.
    materials.set(red, Material::color(Vec3::Z));
    let new_red = materials.color(Vec3::X);
    assert_ne!(new_red, red);
    materials.remove(new_red);
    assert_ne!(materials.color(Vec3::X), new_red);
}

const FRAGMENT: VkShaderStageFlags = VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT;
const SHADERS: [(&str, VkShaderStageFlags); 2] =
    [(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/shaders/material.vert.spv"), VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT), (concat!(env!("CARGO_MANIFEST_DIR"), "/tests/shaders/material.frag.spv"), FRAGMENT)];

/// Une colonne par objet, et une ligne par champ : voir `material.frag`.
const COLUMNS: u32 = 4;
const ROWS: u32 = 3;

/// Un rectangle qui remplit une colonne de l'image.
fn column(index: u32) -> Mesh {
    let left = index as f32 / COLUMNS as f32 * 2.0 - 1.0;
    let right = left + 2.0 / COLUMNS as f32;
    let vertex = |x, y| Vertex { position: Vec3::new(x, y, 0.0), normal: Vec3::Z, uv: Vec2::ZERO, ..Default::default() };
    Mesh {
        vertices: vec![vertex(left, -1.0), vertex(right, -1.0), vertex(right, 1.0), vertex(left, 1.0)],
        indices: vec![0, 1, 2, 2, 3, 0, 0, 2, 1, 2, 0, 3],
        ..Default::default()
    } // visible des deux côtés
}

struct MaterialRenderer {
    meshes: GpuMeshes,
    textures: GpuTextures,
    materials: GpuMaterials,
    frame_sets: Vec<DescriptorSet>,
    layout: PipelineLayout,
    pipeline: Pipeline,
    picture: Picture,
}

impl MaterialRenderer {
    fn new(context: &RenderContext, updates: AssetUpdates, picture: Picture) -> Result<Self, GameError> {
        let set_layout = DescriptorSetLayout::new(context.device, &[VkDescriptorSetLayoutBinding::new(0, VkDescriptorType::VK_DESCRIPTOR_TYPE_STORAGE_BUFFER, FRAGMENT)])?;
        let pool = DescriptorPool::new(context.device, &DescriptorPoolDescription::default())?;
        let frame_sets = (0..context.frames_in_flight).map(|_| pool.allocate_descriptor_set(&set_layout)).collect::<Result<_, _>>()?;
        let layout = PipelineLayout::new(context.device, &PipelineLayoutDescription { set_layouts: &[&set_layout], push_constant_ranges: &[] })?;
        let description = PipelineDescription {
            shaders: &SHADERS.map(|(path, stage)| (Path::new(path), stage)),
            vertex_input_binding_description: &[
                VkVertexInputBindingDescription { binding: 0, stride: size_of::<Vertex>() as u32, input_rate: VkVertexInputRate::VK_VERTEX_INPUT_RATE_VERTEX },
                // Le numéro du matériau, un par objet.
                VkVertexInputBindingDescription { binding: 1, stride: size_of::<u32>() as u32, input_rate: VkVertexInputRate::VK_VERTEX_INPUT_RATE_INSTANCE },
            ],
            vertex_input_attribute_description: &[VkVertexInputAttributeDescription::new(0, 0, VkFormat::VK_FORMAT_R32G32_SFLOAT, 0), VkVertexInputAttributeDescription::new(1, 1, VkFormat::VK_FORMAT_R32_UINT, 0)],
            rendering_color_attachment_formats: &[FORMAT],
            ..Default::default()
        };
        let pipeline = Pipeline::new(context.device, &layout, &description)?;
        Ok(Self {
            meshes: GpuMeshes::new(context, updates.meshes)?,
            textures: GpuTextures::new(context, updates.textures)?,
            materials: GpuMaterials::new(context, updates.materials)?,
            frame_sets,
            layout,
            pipeline,
            picture,
        })
    }
}

impl Renderer for MaterialRenderer {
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
        frame.commands.bind_graphic_descriptor_sets(&self.layout, 0, &[frame_set], &[]);
        frame.commands.bind_vertex_buffers(1, &[(numbers.buffer, numbers.offset)]);
        self.meshes.draw_objects(frame, 0, objects, &self.materials)?;
        self.picture.end(frame);
        Ok(())
    }
}

/// Dessine une frame avec un matériau par colonne.
type Draw<'a> = &'a mut dyn FnMut([Handle<Material>; COLUMNS as usize]) -> Result<(), CoreError>;

/// Laisse `play` dessiner autant de frames qu'il veut, puis renvoie les trois lignes de la dernière.
fn rows_after(play: impl FnOnce(&Materials, Draw) -> Result<(), CoreError>) -> Result<Option<Vec<[u8; 4]>>, CoreError> {
    draw_picture(DeviceDescription { prefer_draw_indirect: true, use_bindless_descriptor: true, ..Default::default() }, (COLUMNS, ROWS), MaterialRenderer::new, |assets, draw| {
        let meshes = (0..COLUMNS).map(|index| assets.meshes.add(column(index))).collect::<Result<Vec<_>, _>>()?;
        play(&assets.materials, &mut |materials| {
            let objects: Vec<_> = meshes.iter().zip(materials).map(|(&mesh, material)| ObjectView::new(Mat4::IDENTITY, mesh, material)).collect();
            draw(&objects)
        })
    })
}

const RED: [u8; 4] = [255, 0, 0, 255];
const GREEN: [u8; 4] = [0, 255, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];
const MAGENTA: [u8; 4] = [255, 0, 255, 255];
const BLACK: [u8; 4] = [0, 0, 0, 255];

#[test]
fn the_shader_reads_every_field() -> Result<(), CoreError> {
    let Some(rows) = rows_after(|materials, draw| {
        let lamp = materials.add(Material { base_color: Vec3::X, metallic: 0.2, roughness: 0.6, emissive: Vec3::Y, ..Default::default() });
        let removed = materials.color(Vec3::ONE);
        materials.remove(removed);
        draw([lamp, materials.color(Vec3::Z), lamp, removed])
    })?
    else {
        return Ok(());
    };
    let (base_colors, others) = rows.split_at(COLUMNS as usize);
    let (emissives, reflections) = others.split_at(COLUMNS as usize);
    assert_eq!(base_colors, [RED, BLUE, RED, BLACK]);
    assert_eq!(emissives, [GREEN, BLACK, GREEN, MAGENTA], "un matériau enlevé devient magenta");
    assert_eq!(reflections[0], [51, 153, 0, 255]);
    Ok(())
}

/// Le GPU dessine encore les frames précédentes pendant que leurs matériaux changent.
#[test]
fn changes_a_material_for_all_its_objects() -> Result<(), CoreError> {
    let rows = rows_after(|materials, draw| {
        let shared = materials.add(Material::color(Vec3::X));
        let kept = materials.color(Vec3::X);
        let mut replaced = materials.color(Vec3::Z);
        draw([shared, shared, kept, replaced])?;
        for color in [Vec3::X, Vec3::Z, Vec3::Y] {
            materials.set(shared, Material::color(Vec3::ONE)); // seul le dernier changement compte
            materials.set(shared, Material::color(color));
            materials.remove(replaced);
            materials.set(replaced, Material::color(Vec3::ONE)); // trop tard : il ne doit pas revenir à la place du suivant
            replaced = materials.add(Material::color(color));
            draw([shared, shared, kept, replaced])?;
        }
        draw([shared, shared, kept, replaced]) // rien n'a changé
    })?;
    if let Some(rows) = rows {
        assert_eq!(rows[..COLUMNS as usize], [GREEN, GREEN, RED, GREEN]);
    }
    Ok(())
}

/// Quand le buffer est trop petit, un plus grand prend sa place, avec le même contenu.
#[test]
fn keeps_the_materials_when_the_buffer_grows() -> Result<(), CoreError> {
    let rows = rows_after(|materials, draw| {
        let first = materials.color(Vec3::X);
        draw([first; 4])?;
        for _ in 0..1_000 {
            materials.add(Material::default());
        }
        let last = materials.color(Vec3::Y);
        draw([first, last, first, last])
    })?;
    if let Some(rows) = rows {
        assert_eq!(rows[..COLUMNS as usize], [RED, GREEN, RED, GREEN]);
    }
    Ok(())
}
