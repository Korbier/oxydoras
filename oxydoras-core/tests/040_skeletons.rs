//! Exemple : déformer un mesh avec un squelette, écrit par le jeu ou lu dans un modèle glTF.
//!
//! Un os est une entité ordinaire. Le jeu, ou une animation, la déplace ; `Scene::build_view` calcule les matrices, et `skinning.glsl` déforme la peau
//! dans le vertex shader. Le `Renderer` n'a qu'un pipeline, pour les objets rigides comme pour les personnages.

mod common;
#[path = "common/picture.rs"]
mod picture;

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use bevy_ecs::prelude::*;
use bytemuck::NoUninit;
use oxydoras_core::error::{CoreError, GameError};
use oxydoras_core::glam::{Mat4, Vec3};
use oxydoras_core::rendering::asset::{AssetUpdates, Assets, Handle};
use oxydoras_core::rendering::mesh::{Mesh, Vertex, VertexJoints};
use oxydoras_core::rendering::{GpuMaterials, GpuMeshes, GpuTextures, RenderContext, RenderFrame, Renderer, Skin, SortedObjects};
use oxydoras_core::scene::{AnimationPlayer, Appearance, Hidden, Joint, JointRange, ModelFile, ModelProblem, Scene, SceneView, Skeleton, SpawnedScene, Transform};
use oxydoras_ext_vulkan::toolkit::context::device::DeviceDescription;
use oxydoras_ext_vulkan::toolkit::descriptor_set::DescriptorSet;
use oxydoras_ext_vulkan::toolkit::descriptor_set::descriptor_pool::{DescriptorPool, DescriptorPoolDescription};
use oxydoras_ext_vulkan::toolkit::descriptor_set::descriptor_set_layout::DescriptorSetLayout;
use oxydoras_ext_vulkan::toolkit::pipeline::pipeline_layout::{PipelineLayout, PipelineLayoutDescription};
use oxydoras_ext_vulkan::toolkit::pipeline::{Pipeline, PipelineDescription};
use oxydoras_ext_vulkan::toolkit::vk::{VkDescriptorSetLayoutBinding, VkDescriptorType, VkFormat, VkShaderStageFlags, VkVertexInputAttributeDescription, VkVertexInputBindingDescription, VkVertexInputRate};
use picture::{FORMAT, Picture, draw_views};

const SHADERS: [(&str, VkShaderStageFlags); 2] = [
    (concat!(env!("CARGO_MANIFEST_DIR"), "/tests/shaders/skinned.vert.spv"), VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT),
    (concat!(env!("CARGO_MANIFEST_DIR"), "/tests/shaders/sorted.frag.spv"), VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT),
];

/// Même disposition que `Object` dans `skinned.vert`.
#[repr(C)]
#[derive(Clone, Copy, NoUninit)]
struct Object {
    world_from_object: Mat4,
    material: u32,
    skin: Skin,
    padding: u32,
}

struct SkinnedRenderer {
    meshes: GpuMeshes,
    textures: GpuTextures,
    materials: GpuMaterials,
    frame_sets: Vec<DescriptorSet>,
    layout: PipelineLayout,
    pipeline: Pipeline,
    picture: Picture,
}

impl SkinnedRenderer {
    fn new(context: &RenderContext, updates: AssetUpdates, picture: Picture) -> Result<Self, GameError> {
        let device = context.device;
        let textures = GpuTextures::new(context, updates.textures)?;
        let buffer = |binding, stage| VkDescriptorSetLayoutBinding::new(binding, VkDescriptorType::VK_DESCRIPTOR_TYPE_STORAGE_BUFFER, stage);
        let (vertex, fragment) = (SHADERS[0].1, SHADERS[1].1);
        let set_layout = DescriptorSetLayout::new(device, &[buffer(0, fragment), buffer(1, vertex), buffer(2, vertex), buffer(3, vertex)])?;
        let pool = DescriptorPool::new(device, &DescriptorPoolDescription::default())?;
        let frame_sets = (0..context.frames_in_flight).map(|_| pool.allocate_descriptor_set(&set_layout)).collect::<Result<_, _>>()?;
        let layout = PipelineLayout::new(device, &PipelineLayoutDescription { set_layouts: &[&set_layout, textures.set_layout()], push_constant_ranges: &[] })?;

        let vec3 = VkFormat::VK_FORMAT_R32G32B32_SFLOAT;
        let description = PipelineDescription {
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
        let pipeline = Pipeline::new(device, &layout, &description)?;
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

impl Renderer for SkinnedRenderer {
    fn render(&mut self, frame: &RenderFrame) -> Result<(), GameError> {
        self.meshes.update(frame)?;
        self.textures.update(frame)?;
        self.materials.update(frame, &self.textures)?;

        let sorted = SortedObjects::new(&frame.view.objects, frame.view.cameras.main(), &self.materials, &self.meshes);
        let objects: Vec<_> = sorted
            .objects()
            .iter()
            .map(|object| Object {
                world_from_object: object.world_from_object,
                material: self.materials.index(object.material),
                skin: self.meshes.skin(object),
                padding: 0,
            })
            .collect();
        let frame_set = &self.frame_sets[frame.index];
        frame_set.link(0, self.materials.buffer())?;
        frame_set.link(1, &frame.arena.push(&objects)?)?;
        frame_set.link(2, &frame.arena.push(&frame.view.joint_matrices)?)?;
        frame_set.link(3, self.meshes.vertex_joints())?;

        self.picture.begin(frame)?;
        frame.commands.bind_graphic_descriptor_sets(&self.layout, 0, &[frame_set, self.textures.set()], &[]);
        frame.commands.bind_graphic_pipeline(&self.pipeline);
        sorted.draw_opaque(frame, &self.meshes)?;
        self.picture.end(frame);
        Ok(())
    }
}

const COLUMNS: u32 = 10;
const NOTHING: [u8; 4] = [0, 0, 0, 0];
const RED: [u8; 4] = [255, 0, 0, 255];
const GREEN: [u8; 4] = [0, 255, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];

/// Met la colonne 0 au bord gauche de l'image : le test compte ensuite en colonnes.
fn image_from_columns() -> Transform {
    Transform::from_translation(Vec3::new(-1.0, 0.0, 0.0)).with_scale(Vec3::new(2.0 / COLUMNS as f32, 1.0, 1.0))
}

/// Un ruban d'une colonne de large, sur toute la hauteur. `joints` : les os de son bord gauche, puis de son bord droit.
fn ribbon(joints: Option<[VertexJoints; 2]>) -> Mesh {
    let vertex = |x, y| Vertex { position: Vec3::new(x, y, 0.0), normal: Vec3::Z, ..Default::default() };
    Mesh {
        vertices: vec![vertex(0.0, -1.0), vertex(1.0, -1.0), vertex(1.0, 1.0), vertex(0.0, 1.0)],
        indices: vec![0, 1, 2, 2, 3, 0],
        joints: joints.map_or(Vec::new(), |[left, right]| vec![left, right, right, left]),
    }
}

/// Un personnage de deux os, tous deux au bord gauche du ruban au départ, puis déplacés de `moves` colonnes.
fn spawn_ribbon(world: &mut World, parent: Entity, mesh: Handle<Mesh>, material: Handle<oxydoras_core::rendering::asset::Material>, moves: [f32; 2]) -> Entity {
    let joints = moves.map(|x| Joint {
        entity: world.spawn((Transform::from_translation(Vec3::X * x), ChildOf(parent))).id(),
        joint_from_mesh: Mat4::IDENTITY,
    });
    // La place du mesh ne compte pas : il suit ses os.
    world.spawn((Appearance::new(mesh, material), Skeleton::new(joints), Transform::from_translation(Vec3::X * 100.0), ChildOf(parent))).id()
}

#[test]
fn the_skin_follows_the_joints() -> Result<(), CoreError> {
    let device = DeviceDescription { prefer_draw_indirect: true, use_bindless_descriptor: true, ..Default::default() };
    let pixels = draw_views(device, (COLUMNS, 1), SkinnedRenderer::new, |assets, draw| {
        let [red, green, blue] = [Vec3::X, Vec3::Y, Vec3::Z].map(|color| assets.materials.color(color));
        let (first, second) = (VertexJoints::rigid(0), VertexJoints::rigid(1));
        // Des meshes de toutes sortes se suivent dans les buffers : chacun doit retrouver ses propres os.
        let rigid = assets.meshes.add(ribbon(None))?;
        let stretched = assets.meshes.add(ribbon(Some([first, second])))?;
        let half = assets.meshes.add(ribbon(Some([first, VertexJoints::new([0, 1, 0, 0], [0.5, 0.5, 0.0, 0.0])])))?;

        let mut scene = Scene::new();
        let world = scene.world_mut();
        let root = world.spawn(image_from_columns()).id();
        world.spawn((Appearance::new(rigid, red), Transform::default(), ChildOf(root)));
        // Le bord gauche avance d'une colonne, et le droit de trois : le ruban s'étire de la colonne 1 à la colonne 4.
        spawn_ribbon(world, root, stretched, green, [1.0, 3.0]);
        // Le bord droit suit ses deux os à moitié : il avance de 6, entre 5 et 7.
        spawn_ribbon(world, root, half, blue, [5.0, 7.0]);
        // Le même mesh que plus haut, avec un autre squelette.
        spawn_ribbon(world, root, stretched, red, [8.0, 8.0]);

        let mut view = SceneView::default();
        scene.build_view(1.0, &mut view);
        assert_eq!(view.joint_matrices.len(), 6);
        draw(&view)
    })?;
    if let Some(pixels) = pixels {
        assert_eq!(pixels, [RED, GREEN, GREEN, GREEN, NOTHING, BLUE, BLUE, NOTHING, RED, NOTHING]);
    }
    Ok(())
}

/// Le shader ne doit jamais lire les os d'un autre personnage.
#[test]
fn a_skeleton_with_too_few_joints_leaves_the_mesh_rigid() -> Result<(), CoreError> {
    let device = DeviceDescription { prefer_draw_indirect: true, use_bindless_descriptor: true, ..Default::default() };
    let pixels = draw_views(device, (COLUMNS, 1), SkinnedRenderer::new, |assets, draw| {
        let mesh = assets.meshes.add(ribbon(Some([VertexJoints::rigid(0), VertexJoints::rigid(2)])))?;
        let mut scene = Scene::new();
        let world = scene.world_mut();
        let root = world.spawn(image_from_columns()).id();
        spawn_ribbon(world, root, mesh, assets.materials.color(Vec3::X), [2.0, 4.0]);
        let mut view = SceneView::default();
        scene.build_view(1.0, &mut view);
        draw(&view)
    })?;
    if let Some(pixels) = pixels {
        let expected: Vec<_> = (0..COLUMNS).map(|column| if column == 2 { RED } else { NOTHING }).collect();
        assert_eq!(pixels, expected, "il suit alors son premier os, d'un bloc");
    }
    Ok(())
}

#[test]
fn the_view_shares_the_joints_of_a_character() {
    let (assets, _updates) = Assets::new();
    let appearance = Appearance::new(assets.meshes.add(ribbon(None)).unwrap(), assets.materials.color(Vec3::ONE));
    let mut scene = Scene::new();
    let world = scene.world_mut();
    let bone = world.spawn(Transform::from_translation(Vec3::Y * 2.0)).id();
    let lost = world.spawn(Transform::from_translation(Vec3::Y * 9.0)).id();
    let skeleton = Skeleton::new([Joint { entity: bone, joint_from_mesh: Mat4::from_translation(Vec3::NEG_Y) }, Joint { entity: lost, joint_from_mesh: Mat4::IDENTITY }]);
    // Un corps et des vêtements : deux matériaux, un squelette.
    let body = world.spawn((appearance, skeleton.clone(), Transform::from_translation(Vec3::X))).id();
    world.spawn((appearance, skeleton));
    world.spawn((appearance, Skeleton::new([]))); // sans os, il est rigide
    world.despawn(lost);

    let mut view = SceneView::default();
    scene.build_view(1.0, &mut view);
    let characters: Vec<_> = view.objects.iter().filter_map(|object| object.joints).collect();
    assert_eq!(characters, [JointRange { first: 0, count: 2 }; 2], "les os ne sont envoyés qu'une fois");
    assert_eq!(view.joint_matrices.len(), 2);
    assert_eq!(view.joint_matrices[0], Mat4::from_translation(Vec3::Y), "2 m plus haut, moins 1 m");

    scene.world_mut().entity_mut(body).insert(Hidden);
    let mut view = SceneView::default();
    scene.build_view(1.0, &mut view);
    assert_eq!(view.objects.len(), 2);
    assert!(view.objects.iter().any(|object| object.joints.is_some()), "les vêtements restent");
}

#[test]
fn weights_always_add_up_to_one() {
    let sum = |joints: VertexJoints| (joints.weights().iter().sum::<f32>() * 65_535.0).round();
    let thirds = VertexJoints::new([4, 5, 6, 7], [1.0, 1.0, 1.0, 0.0]);
    assert_eq!(sum(thirds), 65_535.0);
    assert_eq!(thirds.joints(), [4, 5, 6, 4], "un os sans poids est remplacé : son numéro peut être faux");
    let uneven = VertexJoints::new([0, 1, 2, 3], [6.0, 1.0, 0.5, 0.5]);
    assert_eq!(sum(uneven), 65_535.0);
    assert!((uneven.weights()[0] - 0.75).abs() < 1e-4);

    for weights in [[0.0; 4], [-1.0, 0.0, 0.0, 0.0], [f32::NAN, f32::INFINITY, 0.0, 0.0]] {
        assert_eq!(VertexJoints::new([3, 9, 9, 9], weights), VertexJoints::rigid(3));
    }
    assert_eq!(sum(VertexJoints::new([0, 1, 2, 3], [f32::MAX; 4])), 65_535.0);
}

#[test]
fn a_mesh_has_joints_for_all_its_vertices_or_none() {
    let (assets, _updates) = Assets::new();
    let mut mesh = ribbon(Some([VertexJoints::rigid(0); 2]));
    mesh.joints.pop();
    let error = assets.meshes.add(mesh).unwrap_err().to_string();
    assert!(error.contains("les os de 3 sommets sur 4"), "{error}");
}

/// Un triangle debout, dont la pointe suit le second os. « bend » lève ce second os d'un mètre en une seconde.
///
/// Le mesh vient avant ses os dans la liste des nœuds, et il est déplacé : sa place ne doit pas compter.
const JSON: &str = r#"{
    "asset": { "version": "2.0" },
    "scenes": [{ "nodes": [0, 1] }],
    "nodes": [
        { "name": "skin", "mesh": 0, "skin": 0, "translation": [50, 0, 0] },
        { "name": "hips", "children": [2] },
        { "name": "head", "translation": [0, 1, 0] },
        { "name": "not in the scene" }
    ],
    "skins": [{ "name": "bones", "joints": [1, 2], "inverseBindMatrices": 3 }],
    "meshes": [{ "primitives": [{ "attributes": { "POSITION": 0, "JOINTS_0": 1, "WEIGHTS_0": 2 } }] }],
    "animations": [{ "name": "bend", "samplers": [{ "input": 4, "output": 5 }], "channels": [{ "sampler": 0, "target": { "node": 2, "path": "translation" } }] }],
    "buffers": [{ "uri": "data.bin", "byteLength": 256 }],
    "bufferViews": [{ "buffer": 0, "byteLength": 256 }],
    "accessors": [
        { "bufferView": 0, "byteOffset": 0, "componentType": 5126, "count": 3, "type": "VEC3", "min": [0, 0, 0], "max": [1, 1, 0] },
        { "bufferView": 0, "byteOffset": 36, "componentType": 5121, "count": 3, "type": "VEC4" },
        { "bufferView": 0, "byteOffset": 48, "componentType": 5126, "count": 3, "type": "VEC4" },
        { "bufferView": 0, "byteOffset": 96, "componentType": 5126, "count": 2, "type": "MAT4" },
        { "bufferView": 0, "byteOffset": 224, "componentType": 5126, "count": 2, "type": "SCALAR", "min": [0], "max": [1] },
        { "bufferView": 0, "byteOffset": 232, "componentType": 5126, "count": 2, "type": "VEC3" }
    ]
}"#;

/// Les données de `JSON`, dans l'ordre des accessors.
fn data() -> Vec<u8> {
    let mut data: Vec<u8> = [0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0f32].into_iter().flat_map(f32::to_le_bytes).collect();
    data.extend([[0u8, 0, 0, 0], [0, 0, 0, 0], [1, 0, 0, 0]].concat());
    data.extend([1.0, 0.0, 0.0, 0.0f32].repeat(3).into_iter().flat_map(f32::to_le_bytes));
    data.extend([Mat4::IDENTITY, Mat4::from_translation(Vec3::NEG_Y)].iter().flat_map(Mat4::to_cols_array).flat_map(f32::to_le_bytes));
    data.extend([0.0, 1.0].into_iter().chain([0.0, 1.0, 0.0, 0.0, 2.0, 0.0f32]).flat_map(f32::to_le_bytes));
    data
}

/// Un dossier propre à chaque test : ils tournent en même temps.
fn load(name: &str, json: &str) -> Result<ModelFile, CoreError> {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("skeletons").join(name);
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("data.bin"), data()).unwrap();
    fs::write(folder.join("model.gltf"), json).unwrap();
    ModelFile::load(folder.join("model.gltf"))
}

#[test]
fn a_model_brings_its_skeleton() -> Result<(), CoreError> {
    let (assets, _updates) = Assets::new();
    let file = load("model", JSON)?;
    assert_eq!(file.bounds(), Some((Vec3::ZERO, Vec3::new(1.0, 1.0, 0.0))), "la peau est sur les os, pas à 50 m");
    let model = file.upload(&assets)?;
    let mut scene = Scene::new();
    let world = scene.world_mut();
    let roots = [0.0, 10.0].map(|x| {
        let root = model.spawn(world);
        world.entity_mut(root).insert((AnimationPlayer::new("bend"), Transform::from_translation(Vec3::X * x)));
        root
    });

    scene.update(Duration::from_millis(500));
    let mut view = SceneView::default();
    scene.build_view(1.0, &mut view);
    assert_eq!(view.objects.len(), 2);
    assert_eq!(view.joint_matrices.len(), 4, "chaque exemplaire a ses os");
    for (root, x) in roots.into_iter().zip([0.0, 10.0]) {
        let node = |name| scene.world().get::<SpawnedScene>(root).unwrap().entity(name).unwrap();
        let skeleton = scene.world().get::<Skeleton>(node("skin")).unwrap();
        assert_eq!(skeleton.joints().iter().map(|joint| joint.entity).collect::<Vec<_>>(), [node("hips"), node("head")]);
        let hips = Mat4::from_translation(Vec3::X * x);
        let head = Mat4::from_translation(Vec3::new(x, 0.5, 0.0));
        assert!(view.objects.iter().any(|object| {
            let JointRange { first, .. } = object.joints.unwrap();
            view.joint_matrices[first as usize] == hips && view.joint_matrices[first as usize + 1].abs_diff_eq(head, 1e-6)
        }));
    }
    Ok(())
}

#[test]
fn an_invalid_skeleton_is_refused() {
    let problem = |name: &str, from: &str, to: &str| {
        assert!(JSON.contains(from));
        match load(name, &JSON.replacen(from, to, 1)) {
            Err(CoreError::ModelInvalidContent { cause, .. }) => cause,
            other => panic!("un modèle refusé était attendu : {other:?}"),
        }
    };
    let reason = |name, from, to| match problem(name, from, to) {
        ModelProblem::InvalidSkeleton { skeleton, reason } if skeleton == "squelette n° 0 « bones »" => reason,
        other => panic!("{other:?}"),
    };
    assert_eq!(reason("missing_joint", r#""joints": [1, 2]"#, r#""joints": [1]"#), "un sommet suit l'os n° 1, mais il n'y en a que 1");
    assert_eq!(reason("outside", r#""joints": [1, 2]"#, r#""joints": [1, 3]"#), "nœud n° 3 « not in the scene » n'est pas dans la scène");
    assert_eq!(reason("matrices", r#""count": 2, "type": "MAT4""#, r#""count": 1, "type": "MAT4""#), "il manque des matrices : 1 pour 2 os");
    // Le crate `gltf` en refuse certains lui-même. Le principal est de ne jamais paniquer.
    for (name, from, to) in [
        ("unknown_node", r#""joints": [1, 2]"#, r#""joints": [1, 99]"#),
        ("unknown_skin", r#""skin": 0"#, r#""skin": 7"#),
        ("unknown_matrices", r#""inverseBindMatrices": 3"#, r#""inverseBindMatrices": 33"#),
        ("wrong_matrices", r#""inverseBindMatrices": 3"#, r#""inverseBindMatrices": 0"#),
        ("no_weights", r#", "WEIGHTS_0": 2"#, ""),
        ("wrong_joints", r#""JOINTS_0": 1"#, r#""JOINTS_0": 0"#),
    ] {
        assert!(JSON.contains(from));
        assert!(load(name, &JSON.replacen(from, to, 1)).is_err(), "{name}");
    }
}
