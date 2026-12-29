//! Exemple : donner du relief à une surface plate.
//!
//! Une normal map est une texture qui penche la normale de chaque pixel. Elle est écrite par rapport à la texture : la tangente de chaque sommet dit
//! où est la droite de cette texture sur le mesh. Le moteur la calcule si le mesh ne la donne pas. Le test relit des normales dessinées par le GPU.

mod common;
#[path = "common/picture.rs"]
mod picture;

use std::mem::offset_of;
use std::path::Path;

use oxydoras_core::error::{CoreError, GameError};
use oxydoras_core::glam::{Mat4, Vec2, Vec3, Vec4};
use oxydoras_core::rendering::asset::{AssetUpdates, Assets, Handle, Material, Texture, TextureKind};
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
use picture::{FORMAT, Picture, draw_views};

/// Le haut de la texture sur la surface, tel que `lighting.glsl` le calcule.
fn up(vertex: &Vertex) -> Vec3 {
    vertex.normal.cross(vertex.tangent.truncate()) * vertex.tangent.w
}

#[track_caller]
fn assert_near(actual: Vec3, expected: Vec3) {
    assert!(actual.abs_diff_eq(expected, 1e-4), "{actual} au lieu de {expected}");
}

#[test]
fn the_tangent_follows_the_texture() {
    let mut square = Mesh::square();
    square.compute_tangents();
    assert_eq!((square.vertices.len(), square.vertices[0].tangent), (4, Vec4::new(1.0, 0.0, 0.0, 1.0)));
    assert_near(up(&square.vertices[0]), Vec3::Y);

    // La face droite du cube : vue de la droite, le bord droit de la texture part vers le fond.
    let mut cube = Mesh::cube();
    cube.compute_tangents();
    let right = cube.vertices.iter().find(|vertex| vertex.normal == Vec3::X).unwrap();
    assert_near(right.tangent.truncate(), Vec3::NEG_Z);
    assert_near(up(right), Vec3::Y);

    // Sur une boule, la droite de la texture suit l'équateur.
    let mut sphere = Mesh::sphere(16);
    sphere.compute_tangents();
    for vertex in sphere.vertices.iter().filter(|vertex| vertex.normal.y.abs() < 0.9) {
        assert!(vertex.tangent.truncate().dot(Vec3::Y.cross(vertex.normal).normalize()) > 0.99, "{vertex:?}");
        assert!(up(vertex).y > 0.0, "{vertex:?}");
    }
}

/// Le terrain donne ses propres tangentes, plus vite calculées. Elles suivent celles de MikkTSpace.
#[test]
fn a_terrain_already_has_its_tangents() {
    let terrain = Mesh::terrain(20.0, 40, |x, z| (x * 0.5).sin() * (z * 0.4).cos());
    let mut computed = terrain.clone();
    computed.compute_tangents();
    assert_eq!(computed.vertices.len(), terrain.vertices.len());
    for (own, computed) in terrain.vertices.iter().zip(&computed.vertices) {
        assert!(own.tangent.truncate().is_normalized() && own.tangent.truncate().dot(own.normal).abs() < 1e-3, "{own:?}");
        assert!(own.tangent.truncate().dot(computed.tangent.truncate()) > 0.98 && own.tangent.w == computed.tangent.w, "{own:?}, {computed:?}");
    }
}

/// Deux carrés côte à côte montrent la même texture, l'un à l'endroit, l'autre comme dans un miroir. Ils partagent deux sommets.
#[test]
fn a_mirrored_texture_splits_the_shared_vertices() {
    let vertex = |x: f32, y: f32| Vertex { position: Vec3::new(x, y, 0.0), normal: Vec3::Z, uv: Vec2::new(x.abs(), 1.0 - y), ..Default::default() };
    let mut mesh = Mesh {
        vertices: vec![vertex(-1.0, 0.0), vertex(0.0, 0.0), vertex(1.0, 0.0), vertex(1.0, 1.0), vertex(0.0, 1.0), vertex(-1.0, 1.0)],
        indices: vec![0, 1, 4, 4, 5, 0, 1, 2, 3, 3, 4, 1],
        ..Default::default()
    };
    let corners = |mesh: &Mesh| mesh.indices.iter().map(|index| mesh.vertices[*index as usize].position).collect::<Vec<_>>();
    let before = corners(&mesh);
    mesh.compute_tangents();

    assert_eq!(mesh.vertices.len(), 8);
    assert_eq!(corners(&mesh), before, "la forme n'a pas changé");
    for (corner, index) in mesh.indices.iter().enumerate() {
        let (side, vertex) = (if corner < 6 { -1.0 } else { 1.0 }, mesh.vertices[*index as usize]);
        assert_eq!(vertex.tangent, Vec4::new(side, 0.0, 0.0, side));
        assert_near(up(&vertex), Vec3::Y);
    }

    // Recommencer ne dédouble rien de plus.
    let once = mesh.clone();
    mesh.compute_tangents();
    assert_eq!(mesh, once);
}

/// Un mesh sans coordonnées de texture, ou avec un triangle réduit à un point, reçoit quand même des tangentes utilisables.
#[test]
fn every_vertex_gets_a_usable_tangent() {
    let vertex = |position, normal| Vertex { position, normal, ..Default::default() };
    let mut meshes = [
        // Tourné vers +X : la tangente par défaut de MikkTSpace, +X, ne conviendrait pas.
        Mesh {
            vertices: [Vec3::ZERO, Vec3::NEG_Z, Vec3::Y].map(|position| vertex(position, Vec3::X)).to_vec(),
            indices: vec![0, 1, 2],
            ..Default::default()
        },
        Mesh { vertices: vec![vertex(Vec3::ZERO, Vec3::Y); 4], indices: vec![0, 1, 2], ..Default::default() }, // le dernier sommet ne sert à rien
        Mesh { vertices: vec![vertex(Vec3::ZERO, Vec3::ZERO); 3], indices: vec![0, 1, 2], ..Default::default() },
    ];
    for mesh in &mut meshes {
        mesh.compute_tangents();
        for Vertex { normal, tangent, .. } in &mesh.vertices {
            assert!(tangent.truncate().is_normalized() && tangent.w.abs() == 1.0, "{tangent}");
            assert!(tangent.truncate().dot(*normal).abs() < 1e-4, "{tangent} n'est pas dans la surface");
        }
    }
}

#[test]
fn a_relief_becomes_a_normal_map() {
    assert_eq!(Texture::normal_map(4, 4, |_, _| 7.0).pixels, [FLAT; 16], "une surface plate, même en hauteur, n'a pas de relief");

    // Une marche qui monte vers la droite, de 2 pixels : la normale penche vers la gauche. Le bord droit rejoint le bord gauche et redescend.
    let step = Texture::normal_map(6, 1, |x, _| if x < 3 { 0.0 } else { 2.0 });
    let (left, right) = ([38, 128, 218, 255], [218, 128, 218, 255]);
    assert_eq!(step.pixels, [right, FLAT, left, left, FLAT, right]);
    // Les lignes descendent, mais le vert compte vers le haut.
    let step = Texture::normal_map(1, 6, |_, y| if y < 3 { 0.0 } else { 2.0 });
    let (top, bottom) = ([128, 218, 218, 255], [128, 38, 218, 255]);
    assert_eq!(step.pixels, [bottom, FLAT, top, top, FLAT, bottom]);
}

/// Une moyenne de nombres, et non de couleurs : sans cela, le relief pencherait de loin.
#[test]
fn the_mip_levels_of_a_normal_map_stay_flat() {
    let texture = Texture {
        kind: TextureKind::Data,
        ..Texture::from_fn(2, 2, |x, _| if x == 0 { [38, 128, 218, 255] } else { [218, 128, 218, 255] })
    };
    let smaller = texture.next_mip_level().unwrap();
    assert_eq!((smaller.pixels, smaller.kind), (vec![[128, 128, 218, 255]], TextureKind::Data));
}

const FLAT: [u8; 4] = [128, 128, 255, 255];

const FRAGMENT: VkShaderStageFlags = VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT;
const SHADERS: [(&str, VkShaderStageFlags); 2] =
    [(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/shaders/normal_map.vert.spv"), VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT), (concat!(env!("CARGO_MANIFEST_DIR"), "/tests/shaders/normal_map.frag.spv"), FRAGMENT)];

struct NormalRenderer {
    meshes: GpuMeshes,
    textures: GpuTextures,
    materials: GpuMaterials,
    frame_sets: Vec<DescriptorSet>,
    layout: PipelineLayout,
    pipeline: Pipeline,
    picture: Picture,
}

impl NormalRenderer {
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
                attribute(0, 0, VkFormat::VK_FORMAT_R32G32B32_SFLOAT, offset_of!(Vertex, position)),
                attribute(0, 1, VkFormat::VK_FORMAT_R32G32B32_SFLOAT, offset_of!(Vertex, normal)),
                attribute(0, 2, VkFormat::VK_FORMAT_R32G32_SFLOAT, offset_of!(Vertex, uv)),
                attribute(0, 3, VkFormat::VK_FORMAT_R32G32B32A32_SFLOAT, offset_of!(Vertex, tangent)),
                attribute(1, 4, VkFormat::VK_FORMAT_R32_UINT, 0),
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

impl Renderer for NormalRenderer {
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

/// Dessine une colonne par objet, et renvoie la normale lue au milieu de chacune.
fn normals<const N: usize>(columns: impl FnOnce(&Assets) -> Result<[(Mesh, Handle<Material>); N], CoreError>) -> Result<Option<[Vec3; N]>, CoreError> {
    let device = DeviceDescription { prefer_draw_indirect: true, use_bindless_descriptor: true, ..Default::default() };
    let pixels = draw_views(device, (N as u32, 1), NormalRenderer::new, |assets, draw| {
        let mut view = SceneView::default();
        for (index, (mut mesh, material)) in columns(assets)?.into_iter().enumerate() {
            // Un carré d'un mètre remplit sa colonne. Dans Vulkan, le haut de l'image est à -1.
            let left = index as f32 * 2.0 / N as f32 - 1.0;
            for vertex in &mut mesh.vertices {
                vertex.position = Vec3::new(left + (vertex.position.x + 0.5) * 2.0 / N as f32, vertex.position.y * -2.0, 0.0);
            }
            view.objects.push(ObjectView::new(Mat4::IDENTITY, assets.meshes.add(mesh)?, material));
        }
        draw(&view)
    })?;
    Ok(pixels.map(|pixels| std::array::from_fn(|index| Vec3::from_slice(&pixels[index].map(|value| (f32::from(value) - 128.0) / 127.0)))))
}

#[test]
fn the_normal_map_tilts_the_surface() -> Result<(), CoreError> {
    let result = normals(|assets| {
        let tilted = |color| Texture { kind: TextureKind::Data, ..Texture::from_fn(4, 4, move |_, _| color) };
        let material = |texture| Ok::<_, CoreError>(assets.materials.add(Material { normal_map: Some(assets.textures.add(texture)?), ..Default::default() }));
        let (right, up) = (material(tilted([218, 128, 218, 255]))?, material(tilted([128, 218, 218, 255]))?);
        let plain = assets.materials.add(Material::default());

        // Les positions des sommets changent avant l'envoi : les tangentes doivent déjà être là.
        let mut square = Mesh::square();
        square.compute_tangents();
        let mut mirrored = Mesh::square();
        mirrored.vertices.iter_mut().for_each(|vertex| vertex.uv.x = 1.0 - vertex.uv.x);
        mirrored.compute_tangents();
        // Des tangentes données par le jeu, ici tournées d'un quart de tour, sont gardées.
        let mut turned = square.clone();
        turned.vertices.iter_mut().for_each(|vertex| vertex.tangent = Vec4::new(0.0, 1.0, 0.0, 1.0));
        Ok([(square.clone(), plain), (square.clone(), right), (square, up), (mirrored.clone(), right), (mirrored, up), (turned, right)])
    })?;
    let Some(result) = result else { return Ok(()) };
    let diagonal = |x, y| Vec3::new(x, y, 1.0).normalize();
    let expected = [Vec3::Z, diagonal(1.0, 0.0), diagonal(0.0, 1.0), diagonal(-1.0, 0.0), diagonal(0.0, 1.0), diagonal(0.0, 1.0)];
    for (normal, expected) in result.iter().zip(expected) {
        assert!(normal.abs_diff_eq(expected, 0.012), "{result:?}");
    }
    Ok(())
}

/// Le moteur calcule les tangentes qui manquent, au moment de l'envoi.
#[test]
fn missing_tangents_are_computed_when_the_mesh_is_added() -> Result<(), CoreError> {
    let result = normals(|assets| {
        let right = Texture { kind: TextureKind::Data, ..Texture::from_fn(4, 4, |_, _| [218, 128, 218, 255]) };
        let material = assets.materials.add(Material { normal_map: Some(assets.textures.add(right)?), ..Default::default() });
        Ok([(Mesh::square(), material)])
    })?;
    if let Some([normal]) = result {
        assert!(normal.abs_diff_eq(Vec3::new(1.0, 0.0, 1.0).normalize(), 0.012), "{normal}");
    }
    Ok(())
}
