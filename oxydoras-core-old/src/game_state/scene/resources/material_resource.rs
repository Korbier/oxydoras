use bevy_ecs::prelude::Resource;
use crate::engine::services::asset_service::handles::MaterialHandle;

#[derive(Resource)]
pub struct MaterialResources {
    pub data: Vec<MaterialResource>,
}

impl MaterialResources {
    pub fn new() -> Self {
        MaterialResources {
            data: Vec::new(),
        }
    }
}

pub struct MaterialResource {
    pub name: String,
    pub handle: MaterialHandle,
}