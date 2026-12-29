use std::collections::BTreeSet;
use bevy_ecs::prelude::Entity;
use glam::{Mat4, Vec3};
use crate::rendering::asset::{Handle, Material};
use crate::application::game_state::FrameContext;
use crate::rendering::mesh::Mesh;
use crate::scene::{Appearance, Cameras, Light, LightView, Model, ToneMapping, Transform};

/// Une photo de la scène : tout ce que le [`Renderer`](crate::rendering::Renderer) sait du jeu pour dessiner une frame.
///
/// Les états la remplissent dans [`build_view`](crate::application::game_state::GameState::build_view). Elle ne contient que des valeurs, jamais de
/// lien vers le jeu : le rendu ne dépend pas de la façon dont le jeu range ses objets.
#[derive(Debug, Clone, Default)]
pub struct SceneView {
    /// D'où la scène est vue. Un `Renderer` simple ne dessine que pour [`Cameras::main`].
    pub cameras: Cameras,

    /// Ce qu'il y a à dessiner, dans un ordre quelconque. Rempli par [`Scene::build_view`](crate::scene::Scene::build_view).
    pub objects: Vec<ObjectView>,

    /// Les os de tous les personnages, bout à bout : chaque objet animé y a une [partie](ObjectView::joints). À envoyer au GPU pour `skinning.glsl`, avec
    /// `frame.arena.push(&view.joint_matrices)`. Rempli par [`Scene::build_view`](crate::scene::Scene::build_view).
    pub joint_matrices: Vec<Mat4>,

    /// Les modèles posés, mais pas encore lus. Le `Renderer` ne les dessine pas : [`GpuMeshes::update`](crate::rendering::GpuMeshes::update) s'en sert pour
    /// lire d'abord les plus proches. Rempli par [`Scene::build_view`](crate::scene::Scene::build_view).
    pub awaited_models: Vec<AwaitedModelView>,

    /// Ce qui les éclaire. Rempli lui aussi par [`Scene::build_view`](crate::scene::Scene::build_view), et envoyé au shader par
    /// [`push_lighting`](crate::rendering::push_lighting).
    pub lights: Vec<LightView>,

    /// La lumière qui a rebondi partout : rouge, vert, bleu. Une seule pour toute la scène. Elle évite que les ombres soient noires, donc une
    /// petite valeur suffit, comme 0,03. Noire par défaut.
    pub ambient_light: Vec3,

    /// Les entités, pour l'[inspecteur](crate::rendering::debug::SceneInspector). `None` tant que le jeu n'appelle pas
    /// [`Scene::list_entities`](crate::scene::Scene::list_entities).
    pub entities: Option<Vec<EntityView>>,

    /// Comment afficher une scène en HDR.
    pub tone_mapping: ToneMapping,

    /// Les passes du render graph à couper, par leur nom : voir [`RenderGraph::execute`](crate::rendering::graph::RenderGraph::execute). Vide par
    /// défaut.
    pub disabled_passes: BTreeSet<String>,

    /// Le temps écoulé et les entrées, pour une passe qui en a besoin, comme l'interface de débogage. Rempli par le moteur, après les états.
    pub frame: FrameContext,
}

impl SceneView {
    /// La distance entre la caméra principale et ce point.
    pub(crate) fn camera_distance(&self, position: Vec3) -> f32 {
        self.cameras.main().position.distance(position)
    }
}

/// La racine d'un modèle qui n'est pas encore lu.
#[derive(Debug, Clone)]
pub struct AwaitedModelView {
    pub model: Model,
    /// Dans le monde.
    pub position: Vec3,
}

/// Un objet à dessiner.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ObjectView {
    /// Du repère du mesh vers le monde. Pour un objet à squelette, c'est la matrice de son premier os : un shader sans `skinning.glsl` le montre au bon
    /// endroit, mais rigide.
    pub world_from_object: Mat4,
    pub mesh: Handle<Mesh>,
    pub material: Handle<Material>,
    /// `None` pour un objet rigide.
    pub joints: Option<JointRange>,
}

/// Les os d'un objet, dans [`SceneView::joint_matrices`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JointRange {
    pub first: u32,
    pub count: u32,
}

impl ObjectView {
    /// Un objet rigide.
    pub fn new(world_from_object: Mat4, mesh: Handle<Mesh>, material: Handle<Material>) -> Self {
        Self { world_from_object, mesh, material, joints: None }
    }

    /// L'origine du mesh, dans le monde.
    pub(crate) fn position(&self) -> Vec3 {
        self.world_from_object.w_axis.truncate()
    }
}

/// Une entité, telle que l'inspecteur la montre. Le rendu, lui, se sert d'[`ObjectView`].
#[derive(Debug, Clone, PartialEq)]
pub struct EntityView {
    pub entity: Entity,

    /// 0 en haut de la hiérarchie. Les descendants d'une entité sont juste après elle, avec un nombre plus grand.
    pub depth: usize,

    /// Le composant `Name` de bevy_ecs. Un [fichier de scène](crate::scene::SceneFile) le remplit.
    pub name: Option<String>,

    /// Par rapport au parent, au dernier pas de simulation.
    pub transform: Option<Transform>,
    pub appearance: Option<Appearance>,
    pub light: Option<Light>,
    /// Seulement sur la racine d'un [modèle](crate::scene::Model) animé.
    pub animation: Option<AnimationView>,

    /// Cachée elle-même. Elle peut aussi l'être par un de ses parents.
    pub hidden: bool,
}

/// Les animations d'un modèle, et ce qu'en fait son [`AnimationPlayer`](crate::scene::AnimationPlayer).
#[derive(Debug, Clone, PartialEq)]
pub struct AnimationView {
    /// Celles du modèle, dans l'ordre du fichier.
    pub names: Vec<String>,

    /// Celle qui est jouée. Vide si le modèle n'a pas encore d'`AnimationPlayer`.
    pub name: String,
    /// En secondes. La durée vaut 0 si le modèle n'a pas cette animation.
    pub time: f32,
    pub duration: f32,
    pub speed: f32,
    pub paused: bool,
}
