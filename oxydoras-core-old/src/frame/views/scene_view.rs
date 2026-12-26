use bevy_ecs::prelude::Entity;
use glam::{Mat4, Vec3, Vec4};
use crate::engine::services::asset_service::handles::{MaterialHandle, ModelHandle};

pub struct SceneView {
    pub materials: Vec<Material>,
    pub world_data: WorldData,
    pub models: Vec<ModelObject>,
    pub directional_lights: Vec<DirectionalLight>,
    pub point_lights: Vec<PointLight>,
    pub spot_lights: Vec<SpotLight>,
}

pub struct Material {
    pub index: usize,
    pub name: String,
    pub handle: MaterialHandle,
}

#[repr(C)]
pub struct WorldData {
    pub projection_perspective: Mat4,
    pub projection_orthographic: Mat4,
    pub view: Mat4,
    pub camera_position: Vec3,
}

pub struct ModelObject {
    pub ecs_entity: Entity,
    pub visible: bool,
    pub model: ModelHandle,
    pub transform: Mat4,
    /// Matrices monde des nœuds (pose animée). `None` : le modèle est dessiné dans sa pose de repos.
    pub node_matrices: Option<Vec<Mat4>>,
    /// Clips disponibles et clip joué ; `None` si le modèle n'a pas de lecteur d'animation ou n'est pas chargé.
    pub animation: Option<AnimationInfo>,
}

pub struct AnimationInfo {
    pub clip_index: usize,
    pub clip_names: Vec<String>,
}

pub struct DirectionalLight {
    pub ecs_entity: Entity,
    pub visible: bool,
    pub color: [f32;3],
    pub intensity: f32,
    pub direction: Vec3
}

#[derive(Copy, Clone)]
#[repr(C)]
pub struct PointLight {
    pub ecs_entity: Entity,
    pub visible: bool,
    pub color: [f32;3],
    pub intensity: f32,
    pub attenuation: Vec3,
    pub position: Vec3
}

#[derive(Copy, Clone)]
#[repr(C)]
pub struct SpotLight {
    pub ecs_entity: Entity,
    pub visible: bool,
    pub color: [f32;3],
    pub intensity: f32,
    pub cutoff: Vec4, // x: inner, y: outer (cosine)
    pub attenuation: Vec3,
    pub position: Vec3,
    pub direction: Vec3
}