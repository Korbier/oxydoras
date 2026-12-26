use glam::Mat4;
use oxydoras_core::engine::services::asset_service::assets::model::MeshDrawRange;
use oxydoras_core::engine::services::asset_service::handles::{MaterialHandle, MeshHandle};

pub struct DrawData {
    pub mesh_handle: MeshHandle,
    pub material_handle: MaterialHandle,
    pub model_matrix: Mat4,
    pub joint_offset: u32,
    pub draw_range: Option<MeshDrawRange>,
}

pub struct OpaqueDraw {
    pub data: DrawData,
}

pub struct TransparentDraw {
    pub data: DrawData,
    pub distance_squared: f32,
}

pub struct ResolvedDraws {

}
