use glam::Mat4;

#[repr(C)]
pub struct PushConstants {
    pub model_matrix: Mat4,
    pub material_index: u32,
}
