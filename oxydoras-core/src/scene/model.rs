use std::collections::HashMap;
use std::error::Error;
use std::fmt::{Display, Formatter};
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use bevy_ecs::prelude::{ChildOf, Component, Entity, Name, QueryState, World};
use glam::{Mat4, Vec3};
use tracing::error;
use crate::error::{CoreError, ErrorReport};
use crate::rendering::asset::{AssetState, Assets, Handle, LoadingProgress, Material, Priority, Texture, catch_panic};
use crate::rendering::mesh::Mesh;
use crate::scene::animation::AnimatedModel;
use crate::scene::{Animation, Appearance, Joint, Skeleton, SpawnedScene, Transform, gltf_reader};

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
///         let root = lantern.spawn(scene.world_mut());
///         scene.world_mut().entity_mut(root).insert(Transform::from_translation(Vec3::X * x as f32 * 5.0));
///     }
///     Ok(())
/// }
/// ```
///
/// Chaque nœud du fichier devient une entité, enfant de celle de son parent. Le jeu peut donc y attacher les siennes.
///
/// `load` et `upload` prennent du temps, et bloquent le thread qui les appelle : les images sont décompressées dans l'un, les mipmaps et les tangentes
/// calculées dans l'autre. Pour que le jeu continue pendant ce temps : [`Model::declare_file`].
///
/// Ses [animations](Animation) sont jouées par un [`AnimationPlayer`](crate::scene::AnimationPlayer).
///
/// Un fichier abîmé, ou qui demande une extension inconnue, est refusé. Une image illisible devient magenta, avec un avertissement. Ce que le moteur
/// ne sait pas encore montrer, comme les couleurs des sommets, est ignoré, avec un avertissement aussi.
#[derive(Debug, Clone, PartialEq)]
pub struct ModelFile {
    /// Le nom du fichier, sans son extension.
    pub(super) name: String,
    /// Un parent est toujours avant ses enfants.
    pub(super) nodes: Vec<ModelNode>,
    pub(super) skins: Vec<Vec<ModelJoint>>,
    pub(super) meshes: Vec<Mesh>,
    pub(super) textures: Vec<Texture>,
    pub(super) materials: Vec<FileMaterial>,
    pub(super) animations: Vec<Animation>,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct ModelNode {
    pub name: Option<String>,
    /// Sa place dans la liste des nœuds.
    pub parent: Option<usize>,
    pub transform: Transform,
    pub parts: Vec<Part>,
}

/// Un os, dans un squelette du fichier.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct ModelJoint {
    /// Sa place dans la liste des nœuds.
    pub node: usize,
    pub joint_from_mesh: Mat4,
}

/// Un morceau de nœud, fait d'une seule matière : une « primitive » de glTF. Contient des places dans `ModelFile`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Part {
    pub mesh: usize,
    pub material: usize,
    /// Son squelette. `None` si ses sommets ne suivent aucun os.
    pub skin: Option<usize>,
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

    /// Les mouvements du fichier, dans son ordre.
    pub fn animations(&self) -> &[Animation] {
        &self.animations
    }

    /// Les deux coins opposés de la boîte qui contient tout le modèle, dans son repère : le plus petit et le plus grand `x`, `y` et `z`. `None` si le
    /// modèle n'a rien à dessiner. Rien n'oblige un modèle à faire une taille raisonnable : ceci permet de le mettre à l'échelle.
    ///
    /// Tous les sommets sont parcourus, dans la pose de départ : un bras levé par une animation peut dépasser.
    pub fn bounds(&self) -> Option<(Vec3, Vec3)> {
        let mut matrices: Vec<Mat4> = Vec::with_capacity(self.nodes.len());
        for node in &self.nodes {
            matrices.push(node.parent.map_or(Mat4::IDENTITY, |parent| matrices[parent]) * node.transform.matrix());
        }

        let mut bounds = None;
        for (node, matrix) in self.nodes.iter().zip(&matrices) {
            for part in &node.parts {
                let mesh = &self.meshes[part.mesh];
                let joints: Vec<_> = part.skin.iter().flat_map(|skin| &self.skins[*skin]).map(|joint| matrices[joint.node] * joint.joint_from_mesh).collect();
                for (index, vertex) in mesh.vertices.iter().enumerate() {
                    let position = if joints.is_empty() {
                        matrix.transform_point3(vertex.position)
                    } else {
                        // Le même calcul que `skinning.glsl`.
                        let followed = mesh.joints[index];
                        followed.joints().iter().zip(followed.weights()).map(|(joint, weight)| joints[usize::from(*joint)].transform_point3(vertex.position) * weight).sum()
                    };
                    let (min, max) = bounds.unwrap_or((position, position));
                    bounds = Some((min.min(position), max.max(position)));
                }
            }
        }
        bounds
    }

    /// Envoie au GPU les meshes, les textures et les matériaux.
    pub fn upload(self, assets: &Assets) -> Result<Model, CoreError> {
        let name = self.name.clone();
        let content = self.send(assets)?;
        let index = assets.models.insert_next(AssetState::Ready, None);
        Ok(Model(Arc::new(Shared { index, name, path: None, assets: assets.clone(), content: Arc::new(OnceLock::from(content)) })))
    }

    fn send(self, assets: &Assets) -> Result<ModelContent, CoreError> {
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
        Ok(ModelContent { nodes: self.nodes, skins: self.skins, animations: self.animations, meshes, textures, materials })
    }
}

/// Un modèle à poser dans la scène, autant de fois qu'on veut. Se clone sans rien copier.
///
/// Déclaré avec son fichier, il se pose tout de suite, même si rien n'est encore lu :
///
/// ```no_run
/// use oxydoras_core::error::CoreError;
/// use oxydoras_core::glam::Vec3;
/// use oxydoras_core::rendering::asset::Assets;
/// use oxydoras_core::scene::{Model, Scene, SpawnedScene, Transform};
///
/// # fn play(scene: &mut Scene, assets: &Assets) -> Result<(), CoreError> {
/// let robot = Model::declare_file("robot.glb", assets);
/// let root = robot.spawn(scene.world_mut()); // n'attend pas la lecture
/// scene.world_mut().entity_mut(root).insert(Transform::from_translation(Vec3::X));
///
/// // Plus tard. La racine reçoit ce composant en même temps que ses enfants.
/// if let Some(parts) = scene.world().get::<SpawnedScene>(root) {
///     let hand = parts.entity("Hand")?;
/// }
/// # Ok(())
/// # }
/// ```
///
/// Avec [`ModelFile::upload`], le modèle est déjà lu : [`spawn`](Self::spawn) crée toutes ses entités sur place.
#[derive(Debug, Clone)]
pub struct Model(Arc<Shared>);

#[derive(Debug)]
struct Shared {
    /// Sa place dans `Assets::models`.
    index: usize,
    /// Le nom du fichier, sans son extension.
    name: String,
    /// `None` s'il est venu d'un `ModelFile`.
    path: Option<PathBuf>,
    assets: Assets,
    /// Rempli par le thread de chargement, juste avant que le modèle soit prêt.
    content: Arc<OnceLock<ModelContent>>,
}

/// Le fichier, une fois ses ressources envoyées.
#[derive(Debug)]
struct ModelContent {
    nodes: Vec<ModelNode>,
    skins: Vec<Vec<ModelJoint>>,
    animations: Vec<Animation>,
    meshes: Vec<Handle<Mesh>>,
    textures: Vec<Handle<Texture>>,
    materials: Vec<Handle<Material>>,
}

/// Sur la racine d'un modèle posé avant d'être lu. [`Scene`](crate::scene::Scene) l'enlève en créant les autres entités.
#[derive(Component, Debug)]
pub(super) struct AwaitedModel(pub(super) Model);

impl Model {
    /// Un modèle à lire dans un fichier `.gltf` ou `.glb`. Rien n'est lu avant qu'un exemplaire soit dessiné, ou que le jeu le [demande](Self::request).
    pub fn declare_file(path: impl Into<PathBuf>, assets: &Assets) -> Self {
        let path = path.into();
        let index = assets.models.insert_next(AssetState::Declared, Some(path.display().to_string()));
        Self(Arc::new(Shared { index, name: file_name(&path), path: Some(path), assets: assets.clone(), content: Arc::default() }))
    }

    /// Demande la lecture sans poser le modèle, par exemple derrière un écran de chargement. Sans effet s'il est déjà en route ou prêt.
    ///
    /// Si le fichier est refusé, les journaux disent pourquoi, et la racine de ses exemplaires reste vide. Le demander de nouveau relance la lecture.
    pub fn request(&self) {
        self.start(true);
    }

    /// Comme [`request`](Self::request), avec une [priorité](Priority) imposée, pour le fichier puis pour ses meshes et ses textures. Appelée de nouveau,
    /// elle la change, tant que le modèle attend.
    pub fn request_with(&self, priority: Priority) {
        let Shared { index, assets, .. } = &*self.0;
        assets.models.force(*index, priority);
        self.start(true);
        if let Some(content) = self.content() {
            content.meshes.iter().for_each(|mesh| assets.meshes.request_with(*mesh, priority));
            content.textures.iter().for_each(|texture| assets.textures.request_with(*texture, priority));
        }
    }

    /// Demandé avec d'autres ressources. Ne remplace pas une priorité plus pressée.
    pub(super) fn raise(&self, priority: Priority) {
        let Shared { index, assets, .. } = &*self.0;
        assets.models.raise(*index, priority);
        self.start(false);
        if let Some(content) = self.content() {
            content.raise(assets, priority);
        }
    }

    /// Un exemplaire est dans la vue, à cette distance de la caméra.
    pub(crate) fn request_seen(&self, distance: f32) {
        self.0.assets.models.see(self.0.index, distance);
        self.start(false);
    }

    pub(super) fn index(&self) -> usize {
        self.0.index
    }

    /// Ajoute ce modèle au compte d'un groupe, avec son contenu s'il est lu.
    pub(super) fn count_in(&self, progress: &mut LoadingProgress) {
        let Shared { index, assets, .. } = &*self.0;
        // Compté avant de regarder son contenu : s'il devient prêt entre les deux, il compte encore comme attendu.
        assets.models.count_in(*index, progress);
        if let Some(content) = self.content() {
            content.meshes.iter().for_each(|mesh| assets.meshes.tracker().count_in(mesh.index(), progress));
            content.textures.iter().for_each(|texture| assets.textures.tracker().count_in(texture.index(), progress));
            content.materials.iter().for_each(|material| assets.materials.tracker().count_in(material.index(), progress));
        }
    }

    /// `None` tant que le modèle n'est pas prêt.
    fn content(&self) -> Option<&ModelContent> {
        self.0.content.get().filter(|_| self.state() == AssetState::Ready)
    }

    fn start(&self, retry: bool) {
        let Shared { index, path, assets, content, .. } = &*self.0;
        let Some(path) = path.clone() else { return };
        if !assets.models.request(*index, retry) {
            return;
        }
        let (index, content, loader) = (*index, Arc::clone(content), &assets.loader);
        let assets = assets.for_loader();
        loader.run(Arc::clone(&assets.models), index, move || {
            match catch_panic(|| ModelFile::load(&path)?.send(&assets)) {
                Ok(read) => {
                    let read = content.get_or_init(|| read);
                    // Enlevé pendant la lecture : `remove` ne pouvait pas encore libérer ses ressources.
                    if !assets.models.finish(index) {
                        read.remove(&assets);
                    } else if let Some(priority) = assets.models.forced(index) {
                        read.raise(&assets, priority);
                    }
                }
                Err(reason) => {
                    error!("{} ne sera pas dessiné : {}", path.display(), ErrorReport::from(reason));
                    assets.models.fail(index);
                }
            }
        });
    }

    /// Où en est le modèle. [`Ready`](AssetState::Ready) : le fichier est lu, et ses entités peuvent être créées. Ses meshes et ses textures ont chacun
    /// leur propre état, et peuvent être encore en route vers le GPU.
    pub fn state(&self) -> AssetState {
        self.0.assets.models.state(self.0.index)
    }

    /// Les mouvements du fichier, dans son ordre. Vide tant que le modèle n'est pas lu.
    pub fn animations(&self) -> &[Animation] {
        self.0.content.get().map_or(&[], |content| &content.animations)
    }

    /// La place d'un nœud dans le fichier, sans animation. Le modèle doit être lu.
    pub(super) fn rest_transform(&self, node: usize) -> &Transform {
        &self.0.content.get().expect("un modèle animé est déjà lu").nodes[node].transform
    }

    /// Crée un exemplaire, et renvoie sa racine. Elle s'ajoute aux entités du fichier : son [`Transform`] place tout le modèle, et la détruire les
    /// détruit toutes.
    ///
    /// Les autres entités sont créées ici si le modèle est prêt. Sinon la [`Scene`](crate::scene::Scene) les créera à son arrivée. Le moteur demande la
    /// lecture dès que la racine est dessinée : un modèle [caché](crate::scene::Hidden) attend que le jeu le [demande](Self::request). La racine reçoit alors un [`SpawnedScene`], pour les retrouver par leur nom. glTF permet à deux nœuds d'avoir le même :
    /// il donne le premier.
    pub fn spawn(&self, world: &mut World) -> Entity {
        let root = world.spawn((Name::new(self.0.name.clone()), Transform::default())).id();
        if !self.fill(world, root) {
            world.entity_mut(root).insert(AwaitedModel(self.clone()));
        }
        root
    }

    /// Crée les entités du fichier sous `root`. `false` s'il n'est pas encore lu.
    fn fill(&self, world: &mut World, root: Entity) -> bool {
        match self.state() {
            AssetState::Ready => {}
            AssetState::Removed => return true, // plus rien à attendre
            _ => return false,
        }
        let Some(ModelContent { nodes, skins, meshes, materials, .. }) = self.0.content.get() else { return false };
        let mut entities = Vec::with_capacity(nodes.len());
        let mut names = HashMap::new();
        let mut skinned = Vec::new();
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
                    skinned.push((entity, part.skin));
                }
                // Une entité n'a qu'un mesh et qu'un matériau : il en faut une par morceau.
                parts => parts.iter().for_each(|part| {
                    let entity = world.spawn((appearance(part), ChildOf(entity))).id();
                    skinned.push((entity, part.skin));
                }),
            }
        }
        // À la fin : un os peut venir après le mesh qui le suit.
        let skeletons: Vec<_> = skins.iter().map(|joints| Skeleton::new(joints.iter().map(|joint| Joint { entity: entities[joint.node], joint_from_mesh: joint.joint_from_mesh }))).collect();
        for (entity, skin) in skinned {
            if let Some(skin) = skin {
                world.entity_mut(entity).insert(skeletons[skin].clone());
            }
        }
        world.entity_mut(root).insert((SpawnedScene { root, names }, AnimatedModel { model: self.clone(), nodes: entities }));
        true
    }

    /// Libère sur le GPU tout ce qui vient du fichier, ou annule sa lecture. À faire quand aucun exemplaire ne reste dans la scène : ceux qui restent ne
    /// sont plus dessinés. Les clones de ce `Model` ne servent plus à rien non plus.
    pub fn remove(self) {
        let Shared { index, assets, content, .. } = &*self.0;
        if assets.models.remove(*index, || ()) == AssetState::Ready
            && let Some(content) = content.get()
        {
            content.remove(assets);
        }
    }
}

impl ModelContent {
    fn raise(&self, assets: &Assets, priority: Priority) {
        self.meshes.iter().for_each(|mesh| assets.meshes.raise(*mesh, priority));
        self.textures.iter().for_each(|texture| assets.textures.raise(*texture, priority));
    }

    fn remove(&self, assets: &Assets) {
        self.meshes.iter().for_each(|mesh| assets.meshes.remove(*mesh));
        self.materials.iter().for_each(|material| assets.materials.remove(*material));
        self.textures.iter().for_each(|texture| assets.textures.remove(*texture));
    }
}

/// Complète les modèles posés avant d'être lus, et arrivés depuis.
pub(super) fn fill_awaited_models(world: &mut World, awaited: &mut QueryState<(Entity, &'static AwaitedModel)>) {
    // Presque toujours vide, et alors rien n'est alloué.
    let arrived: Vec<_> = awaited.iter(world).filter(|(_, AwaitedModel(model))| matches!(model.state(), AssetState::Ready | AssetState::Removed)).map(|(root, AwaitedModel(model))| (root, model.clone())).collect();
    for (root, model) in arrived {
        world.entity_mut(root).remove::<AwaitedModel>();
        model.fill(world, root);
    }
}

/// Le nom du fichier, sans son extension.
pub(super) fn file_name(path: &Path) -> String {
    path.file_stem().map_or_else(|| "model".to_string(), |name| name.to_string_lossy().into_owned())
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
    InvalidSkeleton {
        skeleton: String,
        reason: String,
    },
    InvalidAnimation {
        animation: String,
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
            ModelProblem::InvalidSkeleton { skeleton, reason } => write!(f, "{skeleton} : {reason}"),
            ModelProblem::InvalidAnimation { animation, reason } => write!(f, "{animation} : {reason}"),
            ModelProblem::BufferTooShort { buffer, expected, actual } => write!(f, "données n° {buffer} : {actual} octets au lieu de {expected}"),
        }
    }
}

impl Error for ModelProblem {}
