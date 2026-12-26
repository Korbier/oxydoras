use bevy_ecs::prelude::Entity;
use crate::engine::services::asset_service::handles::MaterialHandle;

pub enum SceneCommand {
    EntityHide(Entity),
    EntityShow(Entity),
    /// Joue le clip d'animation `usize` (indice dans `Model::animations`) de l'entité.
    AnimationSelect(Entity, usize),
    ///Force l'application du material soumi
    MaterialSelect(Entity, MaterialHandle),
}
