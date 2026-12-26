use bevy_ecs::prelude::Resource;
use crate::engine::services::asset_service::handles::ModelHandle;

#[derive(Resource)]
pub struct ModelResources {
    pub data: Vec<ModelResource>,
}

impl ModelResources {
    pub fn new() -> Self {
        ModelResources {
            data: Vec::new(),
        }
    }
}

pub struct ModelResource {
    pub name: String,
    pub handle: ModelHandle,
}