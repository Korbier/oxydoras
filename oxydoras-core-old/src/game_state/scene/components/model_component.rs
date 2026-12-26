use bevy_ecs::prelude::Component;
use crate::engine::services::asset_service::handles::{MaterialHandle, ModelHandle};

#[derive(Component)]
pub struct ModelComponent {
    pub handle: ModelHandle
}

impl ModelComponent {
    pub fn new(handle: ModelHandle) -> Self {
        ModelComponent {
            handle
        }
    }
}

#[derive(Component)]
pub struct MaterialOverrideComponent {
    pub handle: MaterialHandle
}


impl MaterialOverrideComponent {
    pub fn new(handle: MaterialHandle) -> Self {
        MaterialOverrideComponent {
            handle
        }
    }
}

