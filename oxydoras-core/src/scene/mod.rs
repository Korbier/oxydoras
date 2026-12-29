//! Ce que contient le jeu, dans une [`Scene`], et ce qu'il en montre au rendu, dans une [`SceneView`].
//!
//! **Le repère** est celui de glTF : main droite, X vers la droite, Y vers le haut. Sans rotation, une caméra regarde vers -Z. Les
//! distances sont en mètres et les angles en radians. Le passage au repère de Vulkan, où Y descend, se fait dans [`Projection`] et
//! nulle part ailleurs.
//!
//! **Les entités** viennent de `bevy_ecs`, que le jeu utilise directement. Il l'ajoute à ses dépendances avec `bevy_ecs.workspace = true`,
//! pour avoir la même version que le moteur. `#[derive(Component)]` ne marche pas sans cela.

mod animation;
mod appearance;
mod camera;
mod cameras;
mod free_camera_controller;
mod gltf_reader;
mod hierarchy;
mod inspection;
mod light;
mod loading_group;
mod model;
mod projection;
mod scene_file;
mod scene_view;
mod skeleton;
mod tone_mapping;
mod transform;

pub use animation::{Animation, AnimationPlayer};
pub use appearance::{Appearance, Hidden};
pub use camera::Camera;
pub use cameras::{CameraId, Cameras};
pub use free_camera_controller::FreeCameraController;
pub use hierarchy::WorldTransforms;
pub use inspection::SceneEdit;
pub use light::{Light, LightKind, LightView};
pub use loading_group::LoadingGroup;
pub use model::{Model, ModelFile, ModelProblem};
pub use projection::Projection;
pub use scene_file::{SceneFile, SceneProblem, SpawnedScene};
pub use scene_view::{AnimationView, AwaitedModelView, EntityView, JointRange, ObjectView, SceneView};
pub use skeleton::{Joint, Skeleton};
pub use tone_mapping::{ToneCurve, ToneMapping};
pub use transform::{PreviousTransform, RenderMatrix, Transform};

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use bevy_ecs::prelude::{ChildOf, Children, Entity, Has, IntoScheduleConfigs, Or, QueryState, Resource, Schedule, With, Without, World};
use bevy_ecs::schedule::{LogLevel, ScheduleBuildSettings};
use bevy_ecs::system::ScheduleSystem;
use glam::Mat4;
use crate::rendering::asset::{Assets, Priority};
use crate::scene::animation::AnimationState;
use crate::scene::model::AwaitedModel;

/// La durée du pas de simulation en cours. Un système la demande avec `Res<SimulationStep>`.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SimulationStep(pub Duration);

/// Les entités du jeu, et les systèmes qui les font avancer.
///
/// Une entité n'est qu'un numéro. Ce qu'elle est vient de ses composants : un [`Transform`] lui donne une place, une [`Appearance`] un
/// mesh et une couleur, une [`Light`] de la lumière, `ChildOf` un parent. Un système est une fonction, appelée à chaque pas de simulation, qui
/// demande les composants dont elle a besoin.
///
/// ```
/// use std::time::Duration;
/// use bevy_ecs::prelude::*;
/// use oxydoras_core::glam::{Quat, Vec3};
/// use oxydoras_core::rendering::asset::Assets;
/// use oxydoras_core::rendering::mesh::Shape;
/// use oxydoras_core::scene::{Appearance, Scene, SceneView, SimulationStep, Transform};
///
/// /// En radians par seconde.
/// #[derive(Component)]
/// struct Spin(f32);
///
/// fn spin(step: Res<SimulationStep>, mut spinning: Query<(&Spin, &mut Transform)>) {
///     for (spin, mut transform) in &mut spinning {
///         transform.rotate(Quat::from_rotation_y(spin.0 * step.0.as_secs_f32()));
///     }
/// }
///
/// let mut scene = Scene::new();
/// scene.add_systems(spin);
///
/// // La tourelle tourne sur le mech, et le suit partout.
/// let (assets, _updates) = Assets::new(); // `_updates` va au `Renderer`
/// let cube = Appearance::new(assets.meshes.shape(Shape::Cube), assets.materials.color(Vec3::ONE));
/// let mech = scene.world_mut().spawn((Transform::from_translation(Vec3::X), cube)).id();
/// scene.world_mut().spawn((Transform::from_translation(Vec3::Y), cube, Spin(1.0), ChildOf(mech)));
///
/// scene.update(Duration::from_millis(16)); // dans `GameState::update`
/// let mut view = SceneView::default(); // reçue par `GameState::build_view`, avec l'interpolation
/// scene.build_view(0.5, &mut view);
/// assert_eq!(view.objects.len(), 2);
///
/// scene.world_mut().despawn(mech); // la tourelle part avec lui
/// ```
///
/// Pour décrire les entités dans un fichier plutôt que dans le code : [`SceneFile`]. Pour un modèle fait dans Blender : [`Model`].
///
/// Une entité s'affiche entre ses deux dernières places. Déplacer les entités dans des systèmes, et non dans `GameState::input` : appelé à
/// chaque image, il donnerait un mouvement saccadé.
pub struct Scene {
    world: World,
    systems: Schedule,

    // Des requêtes gardées d'un appel à l'autre : les créer coûte plus cher que les lancer.
    moving: QueryState<(&'static Transform, &'static mut PreviousTransform)>,
    roots: QueryState<Entity, RootFilter>,
    nodes: QueryState<Node>,
    awaited_models: QueryState<(Entity, &'static AwaitedModel)>,
    animations: AnimationState,

    /// Ce qu'il reste à parcourir dans `build_view`. Vide entre deux appels, mais garde sa mémoire.
    stack: Vec<Pending>,
}

/// Le haut de chaque hiérarchie. Il peut n'être qu'un groupe, sans `Transform`.
type RootFilter = (Without<ChildOf>, Or<(With<Transform>, With<Children>)>);
type Node = (Option<(&'static Transform, &'static PreviousTransform, &'static mut RenderMatrix)>, Option<&'static Appearance>, Option<&'static Light>, Has<Hidden>, Option<&'static AwaitedModel>, Has<Skeleton>, Option<&'static Children>);

/// Une entité à parcourir, avec ce qu'elle tient de son parent.
struct Pending {
    entity: Entity,
    world_from_parent: Mat4,
    hidden: bool,
}

impl Default for Scene {
    fn default() -> Self {
        Self::new()
    }
}

impl Scene {
    pub fn new() -> Self {
        let mut world = World::new();
        world.init_resource::<SimulationStep>();
        hierarchy::watch_hierarchy(&mut world);

        let mut systems = Schedule::default();
        // Deux systèmes qui touchent aux mêmes données sans ordre déclaré : le résultat peut changer d'un lancement à l'autre.
        let ambiguity_detection = if cfg!(debug_assertions) { LogLevel::Warn } else { LogLevel::Ignore };
        systems.set_build_settings(ScheduleBuildSettings { ambiguity_detection, ..Default::default() });

        Self {
            moving: world.query(),
            roots: world.query_filtered(),
            nodes: world.query(),
            awaited_models: world.query(),
            animations: AnimationState::new(&mut world),
            world,
            systems,
            stack: Vec::new(),
        }
    }

    pub fn world(&self) -> &World {
        &self.world
    }

    /// Pour créer, modifier ou détruire des entités.
    pub fn world_mut(&mut self) -> &mut World {
        &mut self.world
    }

    /// Ajoute des systèmes, lancés à chaque [`update`](Self::update). Entre deux systèmes qui touchent aux mêmes composants, choisir l'ordre :
    /// `(first, second).chain()`.
    pub fn add_systems<M>(&mut self, systems: impl IntoScheduleConfigs<ScheduleSystem, M>) -> &mut Self {
        self.systems.add_systems(systems);
        self
    }

    /// Avance d'un pas de simulation : complète les [modèles](Model) qui viennent d'être lus, retient où est chaque entité, fait avancer les
    /// [animations](AnimationPlayer), puis lance les systèmes du jeu, qui ont ainsi le dernier mot sur chaque nœud.
    pub fn update(&mut self, step: Duration) {
        model::fill_awaited_models(&mut self.world, &mut self.awaited_models);
        for (transform, mut previous) in self.moving.iter_mut(&mut self.world) {
            previous.0 = Some(*transform);
        }
        animation::play_animations(&mut self.world, &mut self.animations, Some(step));
        self.world.insert_resource(SimulationStep(step));
        self.systems.run(&mut self.world);
    }

    /// Ajoute à la vue ce qu'il y a à dessiner, et calcule la [`RenderMatrix`] de chaque entité. À appeler une fois par frame, dans
    /// [`GameState::build_view`](crate::application::game_state::GameState::build_view), qui donne les deux paramètres. Les caméras restent au jeu.
    pub fn build_view(&mut self, interpolation: f32, view: &mut SceneView) {
        self.world.flush();
        // Ici aussi : un jeu en pause ou un écran de chargement dessine sans simuler.
        model::fill_awaited_models(&mut self.world, &mut self.awaited_models);
        animation::play_animations(&mut self.world, &mut self.animations, None);
        self.stack.extend(self.roots.iter(&self.world).map(|entity| Pending { entity, world_from_parent: Mat4::IDENTITY, hidden: false }));

        // Du parent vers les enfants. Chacun est interpolé par rapport à son parent : une lune reste ainsi sur son orbite entre deux pas, au
        // lieu de couper tout droit.
        let mut skinned = Vec::new();
        let mut nodes = self.nodes.query_mut(&mut self.world);
        while let Some(Pending { entity, world_from_parent, hidden }) = self.stack.pop() {
            let Ok((place, appearance, light, hidden_itself, awaited_model, has_skeleton, children)) = nodes.get_mut(entity) else {
                continue;
            };
            let hidden = hidden || hidden_itself;

            let mut world_from_entity = world_from_parent;
            if let Some((transform, previous, mut matrix)) = place {
                let displayed = previous.0.unwrap_or(*transform).interpolate(transform, interpolation);
                world_from_entity *= displayed.matrix();
                matrix.0 = world_from_entity;
            }
            if let Some(&Appearance { mesh, material }) = appearance
                && !hidden
            {
                if has_skeleton {
                    skinned.push((view.objects.len(), entity));
                }
                view.objects.push(ObjectView::new(world_from_entity, mesh, material));
            }
            if let Some(&light) = light
                && !hidden
            {
                view.lights.push(LightView::new(&world_from_entity, light));
            }
            if let Some(AwaitedModel(model)) = awaited_model
                && !hidden
            {
                view.awaited_models.push(AwaitedModelView { model: model.clone(), position: world_from_entity.w_axis.truncate() });
            }
            self.stack.extend(children.into_iter().flatten().map(|&entity| Pending { entity, world_from_parent: world_from_entity, hidden }));
        }
        self.view_joints(&skinned, view);
    }

    /// Calcule la place des os. À la fin, car un os peut être n'importe où dans la hiérarchie. `skinned` : des places dans `view.objects`, et leur entité.
    fn view_joints(&self, skinned: &[(usize, Entity)], view: &mut SceneView) {
        // Les morceaux d'un même personnage, un par matériau, partagent leur squelette : il n'est envoyé qu'une fois.
        let mut ranges = HashMap::new();
        for &(object, entity) in skinned {
            let Some(Skeleton(joints)) = self.world.get::<Skeleton>(entity) else { continue };
            let object = &mut view.objects[object];
            let range = *ranges.entry(Arc::as_ptr(joints)).or_insert_with(|| {
                let first = view.joint_matrices.len() as u32;
                view.joint_matrices.extend(joints.iter().map(|joint| {
                    // La place du mesh lui-même ne compte pas, comme le demande glTF : il suit ses os. Elle ne sert que si le jeu a détruit l'os.
                    self.world.get::<RenderMatrix>(joint.entity).map_or(object.world_from_object, |world_from_joint| world_from_joint.0 * joint.joint_from_mesh)
                }));
                JointRange { first, count: joints.len() as u32 }
            });
            if range.count > 0 {
                object.joints = Some(range);
                object.world_from_object = view.joint_matrices[range.first as usize];
            }
        }
    }

    /// Demande tout ce qu'il faut pour dessiner une entité et ses descendants : meshes, textures et modèles. Sert à préparer une pièce avant de la
    /// montrer. Les entités [cachées](Hidden) comptent aussi.
    ///
    /// ```
    /// use bevy_ecs::prelude::Entity;
    /// use oxydoras_core::rendering::asset::{Assets, Priority};
    /// use oxydoras_core::scene::{Hidden, LoadingGroup, Scene};
    ///
    /// /// Derrière l'écran de chargement. `room` porte tous les objets de la pièce.
    /// fn enter(scene: &mut Scene, assets: &Assets, room: Entity) -> LoadingGroup {
    ///     scene.request(room, assets, Priority::Urgent) // la partie commence quand `progress().is_complete()`
    /// }
    ///
    /// /// Pendant la partie. La pièce est prête avant que la porte s'ouvre.
    /// fn prepare(scene: &mut Scene, assets: &Assets, next_room: Entity) {
    ///     scene.world_mut().entity_mut(next_room).insert(Hidden);
    ///     scene.request(next_room, assets, Priority::Background);
    /// }
    /// ```
    ///
    /// La priorité est imposée : elle ne dépend plus de la distance. Une nouvelle demande peut l'augmenter, mais pas la baisser, car une ressource
    /// peut servir dans deux pièces. Ce que le jeu ajoute ensuite à la pièce n'est pas dans le groupe.
    pub fn request(&mut self, entity: Entity, assets: &Assets, priority: Priority) -> LoadingGroup {
        self.world.flush();
        LoadingGroup::request(&self.world, [entity], assets, priority)
    }

    /// Comme [`request`](Self::request), pour toute la scène.
    pub fn request_all(&mut self, assets: &Assets, priority: Priority) -> LoadingGroup {
        self.world.flush();
        let roots: Vec<_> = self.world.query_filtered::<Entity, Without<ChildOf>>().iter(&self.world).collect();
        LoadingGroup::request(&self.world, roots, assets, priority)
    }

    /// La place d'une entité dans le monde au dernier pas de simulation, sans interpolation. `None` si elle n'existe plus ou n'a pas de
    /// [`Transform`]. Dans un système, passer par [`WorldTransforms`].
    pub fn world_from_entity(&mut self, entity: Entity) -> Option<Mat4> {
        // Applique ce qui attend encore, dont le retrait d'une boucle de parents : sans cela, la remontée pourrait ne pas finir.
        self.world.flush();
        hierarchy::world_from_entity(entity, |entity| self.world.get(entity), |entity| self.world.get(entity))
    }
}
