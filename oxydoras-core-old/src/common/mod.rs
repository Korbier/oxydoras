pub mod time;
pub mod color;
pub mod error;
pub mod resources;
pub mod formaters;

#[derive(Copy, Clone, Debug, Default)]
pub struct Dimension(u32, u32);
impl Dimension {
    pub fn new(width: u32, height: u32) -> Self {
        Dimension(width, height)
    }
    pub fn width(&self) -> u32 {
        self.0
    }
    pub fn height(&self) -> u32 {
        self.1
    }
}