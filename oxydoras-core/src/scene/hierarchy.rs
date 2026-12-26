use bevy_ecs::entity::EntityHashSet;
use bevy_ecs::prelude::{ChildOf, Commands, Entity, Insert, Local, On, Query, Remove, World};
use bevy_ecs::system::SystemParam;
use glam::Mat4;
use tracing::error;

use crate::scene::{PreviousTransform, Transform};

/// Dans un système, donne la place d'une entité dans le monde, au pas de simulation en cours.
///
/// ```
/// use bevy_ecs::prelude::*;
/// use oxydoras_core::scene::{Transform, WorldTransforms};
///
/// #[derive(Component)]
/// struct Cannon;
///
/// fn fire(cannons: Query<Entity, With<Cannon>>, transforms: WorldTransforms, mut commands: Commands) {
///     for cannon in &cannons {
///         // Le canon suit sa tourelle, qui suit son mech : son `Transform` seul ne dit pas où il est.
///         let Some(world_from_cannon) = transforms.world_from_entity(cannon) else { continue };
///         commands.spawn(Transform::from_translation(world_from_cannon.w_axis.truncate()));
///     }
/// }
/// ```
///
/// Il lit tous les `Transform`. Le système qui s'en sert ne peut donc pas les modifier : le faire dans un second système.
#[derive(SystemParam)]
pub struct WorldTransforms<'w, 's> {
    transforms: Query<'w, 's, &'static Transform>,
    parents: Query<'w, 's, &'static ChildOf>,
}

impl WorldTransforms<'_, '_> {
    /// `None` si l'entité n'existe plus ou n'a pas de [`Transform`]. Remonte ses parents un par un à chaque appel.
    pub fn world_from_entity(&self, entity: Entity) -> Option<Mat4> {
        world_from_entity(entity, |entity| self.transforms.get(entity).ok(), |entity| self.parents.get(entity).ok())
    }
}

/// Un parent sans `Transform` ne déplace pas ses enfants : il ne sert qu'à les regrouper.
pub(super) fn world_from_entity<'a>(entity: Entity, transform: impl Fn(Entity) -> Option<&'a Transform>, parent: impl Fn(Entity) -> Option<&'a ChildOf>) -> Option<Mat4> {
    let mut matrix = transform(entity)?.matrix();
    let mut current = entity;
    // S'arrête toujours : `parent_set` refuse les boucles.
    while let Some(&ChildOf(parent)) = parent(current) {
        if let Some(transform) = transform(parent) {
            matrix = transform.matrix() * matrix;
        }
        current = parent;
    }
    Some(matrix)
}

pub(super) fn watch_hierarchy(world: &mut World) {
    world.add_observer(parent_set);
    world.add_observer(parent_removed);
}

/// Refuse un parent qui descend de l'entité elle-même. bevy_ecs ne l'interdit que pour une entité qui serait son propre parent ; avec une
/// boucle plus longue, remonter les parents ne finirait jamais.
fn parent_set(event: On<Insert<ChildOf>>, parents: Query<&ChildOf>, mut previous: Query<&mut PreviousTransform>, mut seen: Local<EntityHashSet>, mut commands: Commands) {
    let entity = event.entity;
    forget_previous(entity, &mut previous);

    seen.clear();
    let mut current = entity;
    while let Ok(&ChildOf(parent)) = parents.get(current) {
        if parent == entity {
            error!("[Scene] {entity} descend déjà de l'entité choisie comme parent : elle reste sans parent");
            commands.entity(entity).remove::<ChildOf>();
            return;
        }
        // Dans une insertion groupée, une boucle déjà refusée peut encore être là : les retraits attendent la fin du groupe.
        if !seen.insert(parent) {
            return;
        }
        current = parent;
    }
}

fn parent_removed(event: On<Remove<ChildOf>>, mut previous: Query<&mut PreviousTransform>) {
    forget_previous(event.entity, &mut previous);
}

/// L'ancienne place était relative à l'ancien parent. Interpoler vers la nouvelle ferait passer l'objet par un endroit sans rapport.
fn forget_previous(entity: Entity, previous: &mut Query<&mut PreviousTransform>) {
    if let Ok(mut previous) = previous.get_mut(entity) {
        previous.forget();
    }
}
