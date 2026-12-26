use glam::{camera, Mat4, Vec3};

/// Margin (in radians) kept away from ±π/2 when clamping the camera pitch
/// to prevent gimbal lock / view flip.
const PITCH_CLAMP_MARGIN: f32 = 0.01;

/**
* https://opengl.developpez.com/tutoriels/apprendre-opengl/?page=camera
*/
#[derive(Debug, Clone)]
pub struct Camera {

    pub sensitivity: f32,
    pub speed: f32,
    pub invert_y: bool,
    pub invert_x: bool,

    pub previous_eye: Vec3,
    pub eye: Vec3,

    pub previous_center: Vec3,
    pub center: Vec3,

    pub up: Vec3

}

impl Camera {

    pub fn begin_update(&mut self) {
        self.previous_eye = self.eye;
        self.previous_center = self.center;
    }

    pub fn set(&mut self, center: Vec3, eye: Vec3) {
        self.previous_eye = eye;
        self.previous_center = center;
        self.eye = eye;
        self.center = center;
    }

    fn update_view_state(&mut self, eye: Vec3, center: Vec3) {
        self.center = center;
        self.eye = eye;
    }

    pub fn move_forward(&mut self, delta_time: f32) {

        let direction = (self.center - self.eye).normalize();
        let offset = direction * delta_time * self.speed;

        self.update_view_state(self.eye + offset, self.center + offset);

    }

    pub fn move_backward(&mut self, delta_time: f32) {

        let direction = (self.center - self.eye).normalize();
        let offset = direction * delta_time * self.speed;

        self.update_view_state(self.eye - offset, self.center - offset);

    }

    pub fn move_right(&mut self, delta_time: f32) {
        let direction = (self.center - self.eye).normalize();
        let right = direction.cross(self.up).normalize();
        let offset = right * delta_time * self.speed;
        self.update_view_state(self.eye + offset, self.center + offset);
    }

    pub fn move_left(&mut self, delta_time: f32) {
        let direction = (self.center - self.eye).normalize();
        let right = direction.cross(self.up).normalize();
        let offset = right * delta_time * self.speed;
        self.update_view_state(self.eye - offset, self.center - offset);
    }

    pub fn move_up(&mut self, delta_time: f32) {
        let offset = self.up.normalize() * delta_time * self.speed;
        self.update_view_state(self.eye + offset, self.center + offset);
    }

    pub fn move_down(&mut self, delta_time: f32) {
        let offset = self.up.normalize() * delta_time * self.speed;
        self.update_view_state(self.eye - offset, self.center - offset);
    }

    pub fn rotate_kb(&mut self, x: f32, y: f32) {
        self.rotate_with_speed(x, y, self.speed);
    }

    pub fn rotate(&mut self, x: f32, y: f32) {
        self.rotate_with_speed(x, y, self.sensitivity);
    }

    pub fn rotate_with_speed(&mut self, x: f32, y: f32, speed: f32) {

        // Calcul des angles de rotation
        let yaw   = x * speed * if self.invert_x { -1.0 } else { 1.0 };
        let pitch = y * speed * if self.invert_y { -1.0 } else { 1.0 };

        // Direction actuelle
        let mut direction = (self.center - self.eye).normalize();

        let current_pitch = direction.y.asin();
        let current_yaw = direction.z.atan2(direction.x);

        // Limiter le pitch pour éviter le retournement
        let new_pitch = (current_pitch - pitch).clamp(-std::f32::consts::FRAC_PI_2 + PITCH_CLAMP_MARGIN, std::f32::consts::FRAC_PI_2 - PITCH_CLAMP_MARGIN);
        let new_yaw = current_yaw + yaw;

        direction.x = new_pitch.cos() * new_yaw.cos();
        direction.y = new_pitch.sin();
        direction.z = new_pitch.cos() * new_yaw.sin();
        direction = direction.normalize();

        // Mettre à jour center
        self.update_view_state(self.eye, self.eye + direction);

    }

}

impl Camera {

    pub fn interpolate(&self, factor: f32) -> Mat4 {

        let eye = self.previous_eye.lerp(self.eye, factor);
        let center = self.previous_center.lerp(self.center, factor);

        camera::rh::view::look_at_mat4(
            eye,
            center,
            self.up.normalize(),
        )

    }

}

impl Camera {

    pub fn new(position: Vec3) -> Self {

        let eye = position;
        let center = Vec3::new(0.0, 0.0, 0.0);
        let up = Vec3::new(0.0, 1.0, 0.0);

        let camera = Camera {
            sensitivity: 0.01,
            speed: 1.0,
            invert_y: false,
            invert_x: false,
            previous_eye: eye,
            eye,
            previous_center: center,
            center,
            up
        };

        camera

    }

    pub fn look_at(eye: Vec3, center: Vec3, up: Vec3) -> Self {

        let camera = Camera {
            sensitivity: 0.01,
            speed: 1.0,
            invert_y: false,
            invert_x: false,
            previous_eye: eye,
            eye,
            previous_center: center,
            center,
            up
        };

        camera

    }

}
