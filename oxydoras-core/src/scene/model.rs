use std::collections::HashMap;
use std::error::Error;
use std::fmt::{Display, Formatter};
use std::path::Path;
use std::sync::Arc;
use bevy_ecs::prelude::{ChildOf, Name, World};
use glam::{Mat4, Vec3};
use crate::error::CoreError;
use crate::rendering::asset::{Assets, Handle, Material, Texture};
use crate::rendering::mesh::Mesh;
use crate::scene::{Appearance, SpawnedScene, Transform, gltf_reader};

/// Un modèle lu dans un fichier glTF, `.gltf` ou `.glb`, et encore en mémoire : ni le GPU, ni la scène ne le connaissent.
///
/// Trois étapes mènent à l'écran, et chacune ne connaît que la suivante :
///
/// ```text
/// ModelFile::load ──▶ ModelFile ──upload──▶ Model ──spawn──▶ des entités
///  lit le fichier      des sommets,          des handles      autant de fois qu'on veut
///                      des pixels
/// ```
///
/// ```no_run
/// use oxydoras_core::error::CoreError;
/// use oxydoras_core::glam::Vec3;
/// use oxydoras_core::rendering::asset::Assets;
/// use oxydoras_core::scene::{ModelFile, Scene, Transform};
///
/// fn light_the_street(scene: &mut Scene, assets: &Assets) -> Result<(), CoreError> {
///     let lantern = ModelFile::load("lantern.glb")?.upload(assets)?;
///     for x in 0..10 {
///         // Dix exemplaires, mais un seul mesh sur le GPU.
///         let root = lantern.spawn(scene.world_mut()).root();
///         scene.world_mut().entity_mut(root).insert(Transform::from_translation(Vec3::X * x as f32 * 5.0));
///     }
///     Ok(())
/// }
/// ```
///
/// Chaque nœud du fichier devient une entité, enfant de celle de son parent. Le jeu peut donc y attacher les siennes.
///
/// `load` et `upload` prennent du temps, et bloquent le thread qui les appelle : les images sont décompressées dans l'un, les mipmaps et les tangentes
/// calculées dans l'autre. Les faire pendant un chargement, et de préférence avec `--release`.
///
/// Un fichier abîmé, ou qui demande une extension inconnue, est refusé. Une image illisible devient magenta, avec un avertissement. Ce que le moteur
/// ne sait pas encore montrer, comme la transparence ou les animations, est ignoré, avec un avertissement aussi.
#[derive(Debug, Clone, PartialEq)]
pub struct ModelFile {
    /// Le nom du fichier, sans son extension.
    pub(super) name: String,
    /// Un parent est toujours avant ses enfants.
    pub(super) nodes: Vec<ModelNode>,
    pub(super) meshes: Vec<Mesh>,
    pub(super) textures: Vec<Texture>,
    pub(super) materials: Vec<FileMaterial>,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct ModelNode {
    pub name: Option<String>,
    /// Sa place dans la liste des nœuds.
    pub parent: Option<usize>,
    pub transform: Transform,
    pub parts: Vec<Part>,
}

/// Un morceau de nœud, fait d'une seule matière : une « primitive » de glTF. Contient des places dans `ModelFile`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Part {
    pub mesh: usize,
    pub material: usize,
}

/// Un matériau dont les textures n'ont pas encore de handle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct FileMaterial {
    pub material: Material,
    /// Leur place dans `ModelFile::textures`.
    pub base_color_texture: Option<usize>,
    pub normal_map: Option<usize>,
    pub surface_texture: Option<usize>,
    pub emissive_texture: Option<usize>,
}

impl ModelFile {
    /// Lit et vérifie le fichier, et ceux qu'il cite : ses images, et les données d'un `.gltf`.
    pub fn load<P: AsRef<Path>>(path: P) -> Result<Self, CoreError> {
        gltf_reader::read(path.as_ref())
    }

    /// Les meshes du fichier, un par matériau dans chaque « mesh » glTF. Pour un calcul du jeu, comme une collision : `upload` ne les garde pas.
    pub fn meshes(&self) -> &[Mesh] {
        &self.meshes
    }

    /// Les deux coins opposés de la boîte qui contient tout le modèle, dans son repère : le plus petit et le plus grand `x`, `y` et `z`. `None` si le
    /// modèle n'a rien à dessiner. Rien n'oblige un modèle à faire une taille raisonnable : ceci permet de le mettre à l'échelle.
    ///
    /// Tous les sommets sont parcourus.
    pub fn bounds(&self) -> Option<(Vec3, Vec3)> {
        let mut matrices: Vec<Mat4> = Vec::with_capacity(self.nodes.len());
        let mut bounds = None;
        for node in &self.nodes {
            let matrix = node.parent.map_or(Mat4::IDENTITY, |parent| matrices[parent]) * node.transform.matrix();
            matrices.push(matrix);
            for vertex in node.parts.iter().flat_map(|part| &self.meshes[part.mesh].vertices) {
                let position = matrix.transform_point3(vertex.position);
                let (min, max) = bounds.unwrap_or((position, position));
                bounds = Some((min.min(position), max.max(position)));
            }
        }
        bounds
    }

    /// Envoie au GPU les meshes, les textures et les matériaux.
    pub fn upload(self, assets: &Assets) -> Result<Model, CoreError> {
        let textures = self.textures.into_iter().map(|texture| assets.textures.add(texture)).collect::<Result<Vec<_>, _>>()?;
        let meshes = self.meshes.into_iter().map(|mesh| assets.meshes.add(mesh)).collect::<Result<Vec<_>, _>>()?;
        let texture = |place: Option<usize>| place.map(|place| textures[place]);
        let materials = self
            .materials
            .iter()
            .map(|read| {
                assets.materials.add(Material {
                    base_color_texture: texture(read.base_color_texture),
                    normal_map: texture(read.normal_map),
                    surface_texture: texture(read.surface_texture),
                    emissive_texture: texture(read.emissive_texture),
                    ..read.material
                })
            })
            .collect();
        Ok(Model(Arc::new(Uploaded { name: self.name, nodes: self.nodes, meshes, textures, materials })))
    }
}

/// Un modèle envoyé au GPU, prêt à être posé dans la scène. Se clone sans rien copier.
#[derive(Debug, Clone)]
pub struct Model(Arc<Uploaded>);

#[derive(Debug)]
struct Uploaded {
    name: String,
    nodes: Vec<ModelNode>,
    meshes: Vec<Handle<Mesh>>,
    textures: Vec<Handle<Texture>>,
    materials: Vec<Handle<Material>>,
}

impl Model {
    /// Crée les entités d'un exemplaire. La racine s'ajoute à celles du fichier : elle a un [`Transform`], qui place tout le modèle.
    ///
    /// glTF permet à deux nœuds d'avoir le même nom : [`SpawnedScene::entity`] donne alors le premier.
    pub fn spawn(&self, world: &mut World) -> SpawnedScene {
        let Uploaded { name, nodes, meshes, materials, .. } = &*self.0;
        let root = world.spawn((Name::new(name.clone()), Transform::default())).id();
        let mut entities = Vec::with_capacity(nodes.len());
        let mut names = HashMap::new();
        for node in nodes {
            let parent = node.parent.map_or(root, |parent| entities[parent]);
            let entity = world.spawn((node.transform, ChildOf(parent))).id();
            entities.push(entity);
            if let Some(name) = &node.name {
                world.entity_mut(entity).insert(Name::new(name.clone()));
                names.entry(name.clone()).or_insert(entity);
            }

            let appearance = |part: &Part| Appearance::new(meshes[part.mesh], materials[part.material]);
            match node.parts.as_slice() {
                [part] => {
                    world.entity_mut(entity).insert(appearance(part));
                }
                // Une entité n'a qu'un mesh et qu'un matériau : il en faut une par morceau.
                parts => parts.iter().for_each(|part| {
                    world.spawn((appearance(part), ChildOf(entity)));
                }),
            }
        }
        SpawnedScene { root, names }
    }

    /// Libère sur le GPU tout ce qui vient du fichier. À faire quand aucun exemplaire ne reste dans la scène : ceux qui restent ne sont plus dessinés.
    /// Les clones de ce `Model` ne servent plus à rien non plus.
    pub fn remove(self, assets: &Assets) {
        let Uploaded { meshes, textures, materials, .. } = &*self.0;
        meshes.iter().for_each(|mesh| assets.meshes.remove(*mesh));
        materials.iter().for_each(|material| assets.materials.remove(*material));
        textures.iter().for_each(|texture| assets.textures.remove(*texture));
    }
}

/// Ce qui ne va pas dans un modèle, alors que sa structure est celle d'un fichier glTF.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelProblem {
    /// Le fichier dit qu'on ne peut pas l'afficher sans elle.
    UnsupportedExtension {
        name: String,
    },
    /// Un nœud descend de lui-même, ou de deux parents.
    NotATree {
        node: String,
    },
    InvalidNode {
        node: String,
        reason: String,
    },
    InvalidMesh {
        mesh: String,
        reason: String,
    },
    /// Un fichier de données plus court que prévu.
    BufferTooShort {
        buffer: usize,
        expected: usize,
        actual: usize,
    },
}

impl Display for ModelProblem {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            ModelProblem::UnsupportedExtension { name } => write!(f, "le modèle a besoin de l'extension {name}, que le moteur ne connaît pas"),
            ModelProblem::NotATree { node } => write!(f, "{node} a deux parents, ou descend de lui-même"),
            ModelProblem::InvalidNode { node, reason } => write!(f, "{node} : {reason}"),
            ModelProblem::InvalidMesh { mesh, reason } => write!(f, "{mesh} : {reason}"),
            ModelProblem::BufferTooShort { buffer, expected, actual } => write!(f, "données n° {buffer} : {actual} octets au lieu de {expected}"),
        }
    }
}

impl Error for ModelProblem {}
