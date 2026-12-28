//! Exemple : donner des textures au rendu, et les poser sur des objets.
//!
//! Le jeu fournit des pixels et reçoit un handle, à mettre dans un matériau. Dans le `Renderer`, `GpuTextures` range toutes les textures dans un
//! seul tableau, où le shader cherche celle de chaque matériau. Le test relit une image pour vérifier les couleurs.

mod common;
#[path = "common/picture.rs"]
mod picture;

use std::path::Path;

use oxydoras_core::rendering::asset::{AssetUpdates, Assets, Handle, Material, Texture, TextureKind};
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

const RED: [u8; 4] = [255, 0, 0, 255];
const GREEN: [u8; 4] = [0, 255, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];
const WHITE: [u8; 4] = [255; 4];
const MAGENTA: [u8; 4] = [255, 0, 255, 255];
const BLACK: [u8; 4] = [0, 0, 0, 255];

#[test]
fn refuses_a_texture_the_gpu_cannot_read() {
    let (assets, _updates) = Assets::new();
    let texture = |width, height, count| Texture { width, height, pixels: vec![RED; count], kind: TextureKind::Color };
    assert!(assets.textures.add(texture(3, 2, 6)).is_ok());
    for wrong in [texture(0, 2, 0), texture(3, 2, 5), texture(3, 2, 7), texture(Texture::MAX_SIZE + 1, 1, Texture::MAX_SIZE as usize + 1)] {
        assert!(matches!(assets.textures.add(wrong), Err(CoreError::TextureInvalid { .. })));
    }
}

#[test]
fn each_mip_level_is_half_the_size() {
    let mut level = Texture::from_fn(20, 5, |_, _| [200, 100, 3, 255]);
    let mut sizes = vec![(level.width, level.height)];
    while let Some(next) = level.next_mip_level() {
        next.validate().unwrap();
        assert!(next.pixels.iter().all(|pixel| *pixel == [200, 100, 3, 255]), "une couleur unie reste la même");
        sizes.push((next.width, next.height));
        level = next;
    }
    assert_eq!(sizes, [(20, 5), (10, 2), (5, 1), (2, 1), (1, 1)]);

    // La moitié de la lumière du blanc s'écrit 188 en sRGB, et non 128.
    let half = Texture::from_fn(2, 2, |x, y| if x == y { WHITE } else { BLACK }).next_mip_level().unwrap();
    assert_eq!(half.pixels, [[188, 188, 188, 255]]);
    // Avec une taille impaire, la dernière colonne compte aussi.
    let third = Texture::from_fn(3, 1, |x, _| if x == 2 { WHITE } else { BLACK }).next_mip_level().unwrap();
    assert_eq!(third.pixels, [[156, 156, 156, 255]]);
}

const FRAGMENT: VkShaderStageFlags = VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT;
const SHADERS: [(&str, VkShaderStageFlags); 2] =
    [(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/shaders/texture.vert.spv"), VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT), (concat!(env!("CARGO_MANIFEST_DIR"), "/tests/shaders/texture.frag.spv"), FRAGMENT)];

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
    fn new(context: &RenderContext, updates: AssetUpdates, picture: Picture) -> Result<Self, GameError> {
        let textures = GpuTextures::new(context, updates.textures)?;
        let set_layout = DescriptorSetLayout::new(context.device, &[VkDescriptorSetLayoutBinding::new(0, VkDescriptorType::VK_DESCRIPTOR_TYPE_STORAGE_BUFFER, FRAGMENT)])?;
        let pool = DescriptorPool::new(context.device, &DescriptorPoolDescription::default())?;
        let frame_sets = (0..context.frames_in_flight).map(|_| pool.allocate_descriptor_set(&set_layout)).collect::<Result<_, _>>()?;
        let layout = PipelineLayout::new(context.device, &PipelineLayoutDescription { set_layouts: &[&set_layout, textures.set_layout()], push_constant_ranges: &[] })?;
        let attribute = |binding, location, format, offset| VkVertexInputAttributeDescription::new(binding, location, format, offset as u32);
        let description = PipelineDescription {
            shaders: &SHADERS.map(|(path, stage)| (Path::new(path), stage)),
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
        self.meshes.draw(frame, 0, objects.iter().map(|object| object.mesh))?;
        self.picture.end(frame);
        Ok(())
    }
}

/// Dessine une frame avec un matériau par colonne.
type Draw<'a> = &'a mut dyn FnMut([Handle<Material>; COLUMNS as usize]) -> Result<(), CoreError>;

/// Laisse `play` dessiner autant de frames qu'il veut, puis renvoie les deux lignes de la dernière.
fn rows_after(play: impl FnOnce(&Assets, Draw) -> Result<(), CoreError>) -> Result<Option<Vec<[u8; 4]>>, CoreError> {
    let device = DeviceDescription { prefer_draw_indirect: true, use_bindless_descriptor: true, ..Default::default() };
    draw_picture(device, (COLUMNS * SIDE, SIDE), TextureRenderer::new, |assets, draw| {
        let meshes = (0..COLUMNS).map(|index| assets.meshes.add(column(index))).collect::<Result<Vec<_>, _>>()?;
        play(assets, &mut |materials| {
            let objects: Vec<_> = meshes.iter().zip(materials).map(|(&mesh, material)| ObjectView { world_from_object: Mat4::IDENTITY, mesh, material }).collect();
            draw(&objects)
        })
    })
}

fn plain(color: [u8; 4]) -> Texture {
    Texture::from_fn(4, 4, |_, _| color)
}

#[test]
fn a_texture_covers_the_object() -> Result<(), CoreError> {
    let rows = rows_after(|assets, draw| {
        let four_colors = assets.textures.add(Texture { width: 2, height: 2, pixels: vec![RED, GREEN, BLUE, WHITE], kind: TextureKind::Color })?;
        let white = assets.textures.add(plain(WHITE))?;
        // De loin, un damier fin se réduit à sa couleur moyenne.
        let checkerboard = assets.textures.add(Texture::from_fn(256, 256, |x, y| if (x + y) % 2 == 0 { WHITE } else { BLACK }))?;
        let materials = [Material::textured(four_colors), Material::color(Vec3::X), Material { base_color: Vec3::Y, ..Material::textured(white) }, Material::textured(checkerboard)];
        draw(materials.map(|material| assets.materials.add(material)))
    })?;
    if let Some(rows) = rows {
        // La moitié de la lumière : l'image du test n'est pas en sRGB.
        let grey = rows[6];
        assert!(grey[0].abs_diff(128) <= 1, "{grey:?}");
        assert_eq!(rows[..8], [RED, GREEN, RED, RED, GREEN, GREEN, grey, grey]);
        assert_eq!(rows[8..], [BLUE, WHITE, RED, RED, GREEN, GREEN, grey, grey]);
    }
    Ok(())
}

/// Le GPU dessine encore les frames précédentes pendant que le tableau change.
#[test]
fn replaces_textures_while_the_gpu_is_drawing() -> Result<(), CoreError> {
    let rows = rows_after(|assets, draw| {
        let kept = assets.materials.add(Material::textured(assets.textures.add(plain(RED))?));
        let removed = assets.textures.add(plain(WHITE))?;
        let orphan = assets.materials.add(Material::textured(removed));
        let mut texture = assets.textures.add(plain(WHITE))?;
        let changing = assets.materials.add(Material::textured(texture));
        draw([kept, orphan, changing, kept])?;

        // La place d'une texture enlevée sert à une suivante : `orphan` ne doit jamais la montrer.
        assets.textures.remove(removed);
        for color in [RED, BLUE, RED, BLUE, RED, GREEN] {
            assets.textures.remove(texture);
            assets.textures.remove(texture); // sans effet
            texture = assets.textures.add(plain(color))?;
            assets.materials.set(changing, Material::textured(texture));
            draw([kept, orphan, changing, kept])?;
        }
        Ok(())
    })?;
    if let Some(rows) = rows {
        assert_eq!(rows[..8], [RED, RED, MAGENTA, MAGENTA, GREEN, GREEN, RED, RED]);
    }
    Ok(())
}

#[test]
fn replaces_what_does_not_fit() -> Result<(), CoreError> {
    let rows = rows_after(|assets, draw| {
        // Trois places sont prises par le moteur : du blanc, du magenta, et une normal map sans relief.
        let textures = (0..GpuTextures::MAX_TEXTURES - 2).map(|_| assets.textures.add(Texture::from_fn(1, 1, |_, _| GREEN))).collect::<Result<Vec<_>, _>>()?;
        let [first, .., last, too_many] = textures[..] else { unreachable!() };
        let [first, last, too_many] = [first, last, too_many].map(|texture| assets.materials.add(Material::textured(texture)));
        draw([first, last, too_many, first])
    })?;
    if let Some(rows) = rows {
        assert_eq!(rows[..8], [GREEN, GREEN, GREEN, GREEN, MAGENTA, MAGENTA, GREEN, GREEN]);
    }
    Ok(())
}
