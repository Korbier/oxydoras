use glam::{camera, Mat4};

#[derive(Default, Copy, Clone)]
pub struct Projection(f32, f32, f32, f32, f32);

impl Projection {

    pub fn new(width: f32, height: f32, fov: f32, near: f32, far: f32) -> Self {
        Projection(width, height, fov, near, far)
    }

    pub fn set_width(&mut self, width: f32) {
        self.0 = width;
    }

    pub fn set_height(&mut self, height: f32) {
        self.1 = height;
    }

    pub fn width(&self) -> f32 {
        self.0
    }

    pub fn height(&self) -> f32 {
        self.1
    }

    pub fn fov(&self) -> f32 {
        self.2
    }

    pub fn near(&self) -> f32 {
        self.3
    }

    pub fn far(&self) -> f32 {
        self.4
    }

    pub fn create_perspective_matrix(self) -> Mat4 {

        if self.width() == 0.0 || self.height() == 0.0 {
            return Mat4::IDENTITY;
        }

        let proj = camera::rh::proj::vulkan::perspective(
            self.fov().to_radians(),
            self.width() / self.height(),
            self.near(),
            self.far()
        );

        proj

    }

    pub fn create_orthographic_matrix(self) -> Mat4 {

        if self.width() == 0.0 || self.height() == 0.0 {
            return Mat4::IDENTITY;
        }

        camera::rh::proj::vulkan::orthographic(
            0.0, self.width(), self.height(), 0.0,
            self.near(),
            self.far()
        )

    }

}
