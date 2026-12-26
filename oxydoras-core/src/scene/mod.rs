//! Ce que contient le jeu, dans une [`Scene`], et ce qu'il en montre au rendu, dans une [`SceneView`].
//!
//! **Le repère** est celui de glTF : main droite, X vers la droite, Y vers le haut. Sans rotation, une caméra regarde vers -Z. Les
//! distances sont en mètres et les angles en radians. Le passage au repère de Vulkan, où Y descend, se fait dans [`Projection`] et
//! nulle part ailleurs.
//!
//! **Les entités** viennent de `bevy_ecs`, que le jeu utilise directement. Il l'ajoute à ses dépendances avec `bevy_ecs.workspace = true`,
//! pour avoir la même version que le moteur. `#[derive(Component)]` ne marche pas sans cela.

mod camera;
mod cameras;
mod free_camera_controller;
mod hierarchy;
mod projection;
mod scene_view;
mod transform;

pub use camera::Camera;
pub use cameras::{CameraId, Cameras};
pub use free_camera_controller::FreeCameraController;
pub use hierarchy::WorldTransforms;
pub use projection::Projection;
pub use scene_view::SceneView;
pub use transform::{PreviousTransform, RenderMatrix, Transform};

use std::time::Duration;
use bevy_ecs::prelude::{ChildOf, Children, Entity, IntoScheduleConfigs, Or, QueryState, Resource, Schedule, With, Without, World};
use bevy_ecs::schedule::{LogLevel, ScheduleBuildSettings};
use bevy_ecs::system::ScheduleSystem;
use glam::Mat4;

/// La durée du pas de simulation en cours. Un système la demande avec `Res<SimulationStep>`.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SimulationStep(pub Duration);

/// Les entités du jeu, et les systèmes qui les font avancer.
///
/// Une entité n'est qu'un numéro. Ce qu'elle est vient de ses composants : un [`Transform`] lui donne une place, `ChildOf` un parent. Un
/// système est une fonction, appelée à chaque pas de simulation, qui demande les composants dont elle a besoin.
///
/// ```
/// use std::time::Duration;
/// use bevy_ecs::prelude::*;
/// use oxydoras_core::glam::{Quat, Vec3};
/// use oxydoras_core::scene::{Scene, SimulationStep, Transform};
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
/// let mech = scene.world_mut().spawn(Transform::from_translation(Vec3::X)).id();
/// scene.world_mut().spawn((Transform::from_translation(Vec3::Y), Spin(1.0), ChildOf(mech)));
///
/// scene.update(Duration::from_millis(16)); // dans `GameState::update`
/// scene.interpolate(0.5); // dans `GameState::build_view`
///
/// scene.world_mut().despawn(mech); // la tourelle part avec lui
/// ```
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

    /// Ce qu'il reste à parcourir dans `interpolate`. Vide entre deux appels, mais garde sa mémoire.
    stack: Vec<(Entity, Mat4)>,
}

/// Le haut de chaque hiérarchie. Il peut n'être qu'un groupe, sans `Transform`.
type RootFilter = (Without<ChildOf>, Or<(With<Transform>, With<Children>)>);
type Node = (Option<(&'static Transform, &'static PreviousTransform, &'static mut RenderMatrix)>, Option<&'static Children>);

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

        Self { moving: world.query(), roots: world.query_filtered(), nodes: world.query(), world, systems, stack: Vec::new() }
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

    /// Avance d'un pas de simulation : retient où est chaque entité, puis lance les systèmes.
    pub fn update(&mut self, step: Duration) {
        for (transform, mut previous) in self.moving.iter_mut(&mut self.world) {
            previous.0 = Some(*transform);
        }
        self.world.insert_resource(SimulationStep(step));
        self.systems.run(&mut self.world);
    }

    /// Calcule la [`RenderMatrix`] de chaque entité, une fois par frame. `interpolation` est celui de
    /// [`GameState::build_view`](crate::game_state::GameState::build_view).
    pub fn interpolate(&mut self, interpolation: f32) {
        self.world.flush();
        self.stack.extend(self.roots.iter(&self.world).map(|root| (root, Mat4::IDENTITY)));

        // Du parent vers les enfants. Chacun est interpolé par rapport à son parent : une lune reste ainsi sur son orbite entre deux pas, au
        // lieu de couper tout droit.
        let mut nodes = self.nodes.query_mut(&mut self.world);
        while let Some((entity, world_from_parent)) = self.stack.pop() {
            let Ok((place, children)) = nodes.get_mut(entity) else { continue };
            let world_from_entity = match place {
                Some((transform, previous, mut matrix)) => {
                    let displayed = previous.0.unwrap_or(*transform).interpolate(transform, interpolation);
                    matrix.0 = world_from_parent * displayed.matrix();
                    matrix.0
                }
                None => world_from_parent,
            };
            self.stack.extend(children.into_iter().flatten().map(|child| (*child, world_from_entity)));
        }
    }

    /// La place d'une entité dans le monde au dernier pas de simulation, sans interpolation. `None` si elle n'existe plus ou n'a pas de
    /// [`Transform`]. Dans un système, passer par [`WorldTransforms`].
    pub fn world_from_entity(&mut self, entity: Entity) -> Option<Mat4> {
        // Applique ce qui attend encore, dont le retrait d'une boucle de parents : sans cela, la remontée pourrait ne pas finir.
        self.world.flush();
        hierarchy::world_from_entity(entity, |entity| self.world.get(entity), |entity| self.world.get(entity))
    }
}
