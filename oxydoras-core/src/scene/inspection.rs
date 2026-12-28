use std::cmp::Reverse;
use bevy_ecs::prelude::{Children, Entity, Name};
use glam::{Quat, Vec3};
use crate::rendering::asset::{Handle, Material};
use crate::scene::{Appearance, EntityView, Hidden, Light, PreviousTransform, Scene, SceneView, Transform};

/// Un changement à faire sur une entité, demandé par l'[inspecteur](crate::rendering::debug::SceneInspector). À donner à [`Scene::apply`].
///
/// La position, la rotation et la taille sont séparées : changer la position d'une entité qui tourne ne gêne pas sa rotation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SceneEdit {
    SetTranslation(Entity, Vec3),
    SetRotation(Entity, Quat),
    SetScale(Entity, Vec3),
    SetMaterial(Entity, Handle<Material>),
    /// Remplace la lumière que porte l'entité.
    SetLight(Entity, Light),
    /// Cache l'entité et ses descendants, ou les montre à nouveau.
    SetHidden(Entity, bool),
}

impl Scene {
    /// Décrit toutes les entités dans [`SceneView::entities`], pour l'inspecteur. À appeler dans
    /// [`GameState::build_view`](crate::application::game_state::GameState::build_view), et seulement quand l'inspecteur est ouvert : tout est recopié à
    /// chaque frame.
    pub fn list_entities(&mut self, view: &mut SceneView) {
        self.world.flush();
        let mut roots: Vec<_> = self.roots.iter(&self.world).collect();
        // bevy_ecs change une entité de place quand elle gagne ou perd un composant. Sans tri, sa ligne sauterait quand on la cache.
        // À l'envers, car `pop` prend la fin.
        roots.sort_by_key(|root| Reverse(root.index_u32()));

        let mut pending: Vec<_> = roots.into_iter().map(|root| (root, 0)).collect();
        let mut entities = Vec::new();
        while let Some((entity, depth)) = pending.pop() {
            entities.push(EntityView {
                entity,
                depth,
                name: self.world.get::<Name>(entity).map(|name| name.as_str().to_string()),
                transform: self.world.get(entity).copied(),
                appearance: self.world.get(entity).copied(),
                light: self.world.get(entity).copied(),
                hidden: self.world.get::<Hidden>(entity).is_some(),
            });
            let children = self.world.get::<Children>(entity);
            pending.extend(children.into_iter().flatten().rev().map(|&child| (child, depth + 1)));
        }
        view.entities = Some(entities);
    }

    /// Fait un changement demandé par l'inspecteur. À appeler dans [`GameState::input`](crate::application::game_state::GameState::input).
    ///
    /// Sans effet si l'entité n'existe plus, n'a plus le composant à changer, ou si un nombre est infini.
    pub fn apply(&mut self, edit: SceneEdit) {
        match edit {
            SceneEdit::SetTranslation(entity, translation) if translation.is_finite() => self.edit_transform(entity, |transform| transform.translation = translation),
            SceneEdit::SetRotation(entity, rotation) if rotation.is_finite() => self.edit_transform(entity, |transform| transform.rotation = rotation),
            SceneEdit::SetScale(entity, scale) if scale.is_finite() => self.edit_transform(entity, |transform| transform.scale = scale),
            SceneEdit::SetMaterial(entity, material) => {
                if let Some(mut appearance) = self.world.get_mut::<Appearance>(entity) {
                    appearance.material = material;
                }
            }
            SceneEdit::SetLight(entity, light) if light.is_finite() => {
                if let Some(mut current) = self.world.get_mut::<Light>(entity) {
                    *current = light;
                }
            }
            SceneEdit::SetTranslation(..) | SceneEdit::SetRotation(..) | SceneEdit::SetScale(..) | SceneEdit::SetLight(..) => {}
            SceneEdit::SetHidden(entity, hidden) => {
                let Ok(mut entity) = self.world.get_entity_mut(entity) else { return };
                if hidden {
                    entity.insert(Hidden);
                } else {
                    entity.remove::<Hidden>();
                }
            }
        }
    }

    fn edit_transform(&mut self, entity: Entity, edit: impl FnOnce(&mut Transform)) {
        let Some(mut transform) = self.world.get_mut::<Transform>(entity) else { return };
        edit(&mut transform);
        // Visible tout de suite, même si la simulation est arrêtée.
        if let Some(mut previous) = self.world.get_mut::<PreviousTransform>(entity) {
            previous.forget();
        }
    }
}
