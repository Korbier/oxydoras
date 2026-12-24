#[derive(Debug, Copy, Clone)]
pub struct QueueIndices {
    pub graphics_family: u32,
    pub compute_family: u32,
    pub transfer_family: u32,
    pub present_family: u32,
}
