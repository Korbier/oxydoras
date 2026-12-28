//! Exemple : dessiner des objets transparents, découpés, à deux faces ou en miroir, avec `SortedObjects`.
//!
//! Il range les objets dans l'ordre du dessin, et choisit pour chacun les faces à montrer. Le `Renderer` n'a que deux pipelines : un pour ce qui est
//! opaque, un pour ce qui se mélange. Le test relit l'image, sans profondeur : ce qui est devant ne l'est que parce qu'il est dessiné après.

mod common;
#[path = "common/picture.rs"]
mod picture;

use std::f32::consts::PI;
use std::path::Path;

use bytemuck::NoUninit;
use oxydoras_core::error::{CoreError, GameError};
use oxydoras_core::glam::{Mat4, Vec3};
use oxydoras_core::rendering::asset::{AssetUpdates, Assets, Handle, Material, Texture, Transparency};
use oxydoras_core::rendering::mesh::{Mesh, Shape, Vertex};
use oxydoras_core::rendering::{GpuMaterials, GpuMeshes, GpuTextures, RenderContext, RenderFrame, Renderer, SortedObjects};
use oxydoras_core::scene::{Camera, Cameras, ObjectView, SceneView};
use oxydoras_ext_vulkan::toolkit::context::device::DeviceDescription;
use oxydoras_ext_vulkan::toolkit::descriptor_set::DescriptorSet;
use oxydoras_ext_vulkan::toolkit::descriptor_set::descriptor_pool::{DescriptorPool, DescriptorPoolDescription};
use oxydoras_ext_vulkan::toolkit::descriptor_set::descriptor_set_layout::DescriptorSetLayout;
use oxydoras_ext_vulkan::toolkit::pipeline::pipeline_layout::{PipelineLayout, PipelineLayoutDescription};
use oxydoras_ext_vulkan::toolkit::pipeline::{Pipeline, PipelineDescription};
use oxydoras_ext_vulkan::toolkit::vk::{VkDescriptorSetLayoutBinding, VkDescriptorType, VkFormat, VkPipelineColorBlendAttachmentState, VkShaderStageFlags, VkVertexInputAttributeDescription, VkVertexInputBindingDescription, VkVertexInputRate};
use picture::{FORMAT, Picture, draw_views};

const SHADERS: [(&str, VkShaderStageFlags); 2] = [
    (concat!(env!("CARGO_MANIFEST_DIR"), "/tests/shaders/sorted.vert.spv"), VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT),
    (concat!(env!("CARGO_MANIFEST_DIR"), "/tests/shaders/sorted.frag.spv"), VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT),
];

const COLUMNS: u32 = 5;
const RED: [u8; 4] = [255, 0, 0, 255];
const NOTHING: [u8; 4] = [0, 0, 0, 0];

/// Même disposition que `Object` dans `sorted.vert`.
#[repr(C)]
#[derive(Clone, Copy, NoUninit)]
struct Object {
    world_from_object: Mat4,
    material: u32,
    padding: [u32; 3],
}

struct SortedRenderer {
    meshes: GpuMeshes,
    textures: GpuTextures,
    materials: GpuMaterials,
    frame_sets: Vec<DescriptorSet>,
    layout: PipelineLayout,
    opaque: Pipeline,
    blended: Pipeline,
    picture: Picture,
}

impl SortedRenderer {
    fn new(context: &RenderContext, updates: AssetUpdates, picture: Picture) -> Result<Self, GameError> {
        let device = context.device;
        let textures = GpuTextures::new(context, updates.textures)?;
        let buffer = |binding, stage| VkDescriptorSetLayoutBinding::new(binding, VkDescriptorType::VK_DESCRIPTOR_TYPE_STORAGE_BUFFER, stage);
        let set_layout = DescriptorSetLayout::new(device, &[buffer(0, SHADERS[1].1), buffer(1, SHADERS[0].1)])?;
        let pool = DescriptorPool::new(device, &DescriptorPoolDescription::default())?;
        let frame_sets = (0..context.frames_in_flight).map(|_| pool.allocate_descriptor_set(&set_layout)).collect::<Result<_, _>>()?;
        let layout = PipelineLayout::new(device, &PipelineLayoutDescription { set_layouts: &[&set_layout, textures.set_layout()], push_constant_ranges: &[] })?;

        let vec3 = VkFormat::VK_FORMAT_R32G32B32_SFLOAT;
        let opaque = PipelineDescription {
            shaders: &SHADERS.map(|(path, stage)| (Path::new(path), stage)),
            vertex_input_binding_description: &[VkVertexInputBindingDescription { binding: 0, stride: size_of::<Vertex>() as u32, input_rate: VkVertexInputRate::VK_VERTEX_INPUT_RATE_VERTEX }],
            vertex_input_attribute_description: &[
                VkVertexInputAttributeDescription::new(0, 0, vec3, std::mem::offset_of!(Vertex, position) as u32),
                VkVertexInputAttributeDescription::new(0, 1, vec3, std::mem::offset_of!(Vertex, normal) as u32),
            ],
            rendering_color_attachment_formats: &[FORMAT],
            dynamic_states: &SortedObjects::DYNAMIC_STATES,
            ..Default::default()
        };
        let blended = PipelineDescription {
            color_blend_attachment_states: &[VkPipelineColorBlendAttachmentState::with_blending()],
            depth_write_enable: false,
            ..opaque
        };
        Ok(Self {
            meshes: GpuMeshes::new(context, updates.meshes)?,
            textures,
            materials: GpuMaterials::new(context, updates.materials)?,
            frame_sets,
            opaque: Pipeline::new(device, &layout, &opaque)?,
            blended: Pipeline::new(device, &layout, &blended)?,
            layout,
            picture,
        })
    }
}

impl Renderer for SortedRenderer {
    fn render(&mut self, frame: &RenderFrame) -> Result<(), GameError> {
        self.meshes.update(frame)?;
        self.textures.update(frame)?;
        self.materials.update(frame, &self.textures)?;

        let sorted = SortedObjects::new(&frame.view.objects, frame.view.cameras.main(), &self.materials, &self.meshes);
        let objects: Vec<_> = sorted.objects().iter().map(|object| Object { world_from_object: object.world_from_object, material: self.materials.index(object.material), padding: [0; 3] }).collect();
        let frame_set = &self.frame_sets[frame.index];
        frame_set.link(0, self.materials.buffer())?;
        frame_set.link(1, &frame.arena.push(&objects)?)?;

        self.picture.begin(frame)?;
        frame.commands.bind_graphic_descriptor_sets(&self.layout, 0, &[frame_set, self.textures.set()], &[]);
        frame.commands.bind_graphic_pipeline(&self.opaque);
        sorted.draw_opaque(frame, &self.meshes)?;
        frame.commands.bind_graphic_pipeline(&self.blended);
        sorted.draw_blended(frame, &self.meshes)?;
        self.picture.end(frame);
        Ok(())
    }
}

/// Dessine une fois les objets, vus par une caméra placée sur l'axe Z.
fn picture_of(camera_z: f32, objects: impl FnOnce(&Assets) -> Result<Vec<ObjectView>, CoreError>) -> Result<Option<Vec<[u8; 4]>>, CoreError> {
    let device = DeviceDescription { prefer_draw_indirect: true, use_bindless_descriptor: true, ..Default::default() };
    draw_views(device, (COLUMNS, 1), SortedRenderer::new, |assets, draw| draw(&SceneView { cameras: Cameras::new(Camera::new(Vec3::Z * camera_z)), objects: objects(assets)?, ..Default::default() }))
}

/// Un carré d'un mètre, agrandi pour remplir une colonne. `transform` s'applique avant, autour de son centre.
fn in_column(assets: &Assets, column: u32, material: Handle<Material>, transform: Mat4) -> ObjectView {
    let width = 2.0 / COLUMNS as f32;
    let place = Mat4::from_translation(Vec3::X * ((column as f32 + 0.5) * width - 1.0)) * Mat4::from_scale(Vec3::new(width, 2.0, 1.0));
    ObjectView { world_from_object: place * transform, mesh: assets.meshes.shape(Shape::Square), material }
}

#[test]
fn shows_the_right_faces() -> Result<(), CoreError> {
    let pixels = picture_of(10.0, |assets| {
        let red = assets.materials.color(Vec3::X);
        let two_sided = assets.materials.add(Material { double_sided: true, ..Material::color(Vec3::X) });
        let from_behind = Mat4::from_rotation_y(PI);
        let mirror = Mat4::from_scale(Vec3::new(-1.0, 1.0, 1.0));
        Ok(vec![
            in_column(assets, 0, red, Mat4::IDENTITY),
            in_column(assets, 1, red, from_behind),
            in_column(assets, 2, two_sided, from_behind),
            // Dans un miroir, l'avant reste l'avant, et l'arrière l'arrière.
            in_column(assets, 3, red, mirror),
            in_column(assets, 4, two_sided, mirror * from_behind),
        ])
    })?;
    if let Some(pixels) = pixels {
        // Du blanc voudrait dire que la normale regarde de l'autre côté.
        assert_eq!(pixels, [RED, NOTHING, RED, RED, RED]);
    }
    Ok(())
}

#[test]
fn a_cutout_has_holes() -> Result<(), CoreError> {
    let pixels = picture_of(10.0, |assets| {
        let material = |opacity, transparency| -> Result<_, CoreError> {
            let texture = assets.textures.add(Texture::from_fn(4, 4, |_, _| [255, 0, 0, opacity]))?;
            Ok(assets.materials.add(Material { transparency, ..Material::textured(texture) }))
        };
        let cutout = Transparency::Cutout { threshold: 0.5 };
        let materials = [material(120, cutout)?, material(140, cutout)?, material(0, Transparency::Opaque)?, material(120, Transparency::Cutout { threshold: 0.4 })?];
        Ok((0..).zip(materials).map(|(column, material)| in_column(assets, column, material, Mat4::IDENTITY)).collect())
    })?;
    if let Some(pixels) = pixels {
        assert_eq!(pixels, [NOTHING, RED, RED, RED, NOTHING], "au-dessus du seuil, un pixel est tout à fait opaque");
    }
    Ok(())
}

/// Un mur blanc, une vitre rouge devant lui, puis une verte. Vu de l'autre côté, c'est la rouge qui est la plus proche.
#[test]
fn blends_from_the_farthest_to_the_nearest() -> Result<(), CoreError> {
    let half = Transparency::Blended { opacity: 0.5 };
    let view = |camera_z, order: [usize; 3]| {
        picture_of(camera_z, |assets| {
            let glass = |base_color| assets.materials.add(Material { transparency: half, ..Material::color(base_color) });
            let wall = in_column(assets, 0, assets.materials.color(Vec3::ONE), Mat4::IDENTITY);
            let red = in_column(assets, 0, glass(Vec3::X), Mat4::from_translation(Vec3::Z));
            // Cette vitre est loin de l'origine de son mesh : c'est son milieu qui compte.
            let mut mesh = Mesh::square();
            mesh.vertices.iter_mut().for_each(|vertex| vertex.position.z += 2.0);
            let green = ObjectView { mesh: assets.meshes.add(mesh)?, ..in_column(assets, 0, glass(Vec3::Y), Mat4::IDENTITY) };
            Ok(order.map(|index| [wall, red, green][index]).to_vec())
        })
    };
    // Dans tous les ordres : le jeu n'a pas à s'en soucier.
    for order in [[0, 1, 2], [2, 1, 0], [1, 0, 2], [2, 0, 1]] {
        let (Some(front), Some(back)) = (view(10.0, order)?, view(-10.0, order)?) else { return Ok(()) };
        let assert_near = |pixel: [u8; 4], expected: [u8; 3]| assert!(pixel.iter().zip(expected).all(|(value, expected)| value.abs_diff(expected) <= 1), "{pixel:?} au lieu de {expected:?}");
        assert_near(front[0], [128, 191, 64]);
        assert_near(back[0], [191, 128, 64]);
    }
    Ok(())
}
