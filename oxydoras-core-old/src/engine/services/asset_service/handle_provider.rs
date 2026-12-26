use std::sync::atomic::{AtomicU64, Ordering};
use crate::engine::services::asset_service::handles::{MaterialHandle, MeshHandle, ModelHandle, TextureHandle};

#[derive(Debug)]
pub struct HandleProvider {
    next_id: AtomicU64,
}

impl HandleProvider {

    pub fn new() -> Self {
        Self {
            next_id: AtomicU64::new(0),
        }
    }

    fn allocate(&self) -> u64 {
        self.next_id.fetch_add( 1, Ordering::Relaxed,)
    }

    pub fn mesh_handle(&self) -> MeshHandle {
        MeshHandle(self.allocate())
    }

    pub fn material_handle(&self) -> MaterialHandle {
        MaterialHandle(self.allocate())
    }

    pub fn texture_handle(&self) -> TextureHandle {
        TextureHandle(self.allocate())
    }

    pub fn model_handle(&self) -> ModelHandle {
        ModelHandle(self.allocate())
    }

}