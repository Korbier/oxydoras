use std::f32::consts::FRAC_PI_2;
use glam::{EulerRot, Mat4, Quat, Vec3};
use crate::scene::Projection;

/// D'où l'on voit la scène.
///
/// ```
/// use oxydoras_core::glam::Vec3;
/// use oxydoras_core::scene::Camera;
///
/// let mut camera = Camera::new(Vec3::new(0.0, 2.0, 5.0));
/// camera.look_at(Vec3::ZERO);
/// let clip_from_world = camera.clip_from_world(16.0 / 9.0); // à donner au vertex shader
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Camera {
    pub position: Vec3,

    /// La direction, de gauche à droite, en radians. À 0, elle regarde vers -Z. Positif : vers la gauche.
    pub yaw: f32,

    /// L'inclinaison, de -π/2 (vers le sol) à π/2 (vers le ciel).
    pub pitch: f32,

    pub projection: Projection,
}

impl Camera {
    pub fn new(position: Vec3) -> Self {
        Self { position, ..Default::default() }
    }

    /// Tourne la caméra vers un point. Sans effet si elle est déjà dessus.
    pub fn look_at(&mut self, target: Vec3) {
        if let Some(direction) = (target - self.position).try_normalize() {
            self.pitch = direction.y.clamp(-1.0, 1.0).asin();
            // À la verticale, toutes les directions se valent : garder celle d'avant.
            if direction.x != 0.0 || direction.z != 0.0 {
                self.yaw = (-direction.x).atan2(-direction.z);
            }
        }
    }

    /// Tourne la caméra, sans qu'elle puisse basculer la tête en bas.
    pub fn rotate(&mut self, yaw: f32, pitch: f32) {
        self.yaw = (self.yaw + yaw).rem_euclid(std::f32::consts::TAU);
        self.pitch = (self.pitch + pitch).clamp(-FRAC_PI_2, FRAC_PI_2);
    }

    pub fn forward(&self) -> Vec3 {
        self.rotation() * Vec3::NEG_Z
    }

    /// Toujours à l'horizontale.
    pub fn right(&self) -> Vec3 {
        self.rotation() * Vec3::X
    }

    /// Du monde vers la caméra, pour qui a besoin des deux étapes séparées.
    pub fn view_from_world(&self) -> Mat4 {
        Mat4::from_rotation_translation(self.rotation(), self.position).inverse()
    }

    /// Du monde vers l'écran. `aspect_ratio` vient de [`RenderFrame::aspect_ratio`](crate::rendering::RenderFrame::aspect_ratio).
    pub fn clip_from_world(&self, aspect_ratio: f32) -> Mat4 {
        self.projection.clip_from_view(aspect_ratio) * self.view_from_world()
    }

    fn rotation(&self) -> Quat {
        Quat::from_euler(EulerRot::YXZ, self.yaw, self.pitch, 0.0)
    }
}
