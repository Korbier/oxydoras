use bevy_ecs::component::Component;
use glam::{Mat4, Quat, Vec3};

/**
    USAGE

    // début du tick fixe
    transform.begin_fixed_update();

    // simulation
    transform.translate(...);
    transform.rotate(...);
    transform.scale(...);

    // rendu
    let model = transform.interpolate(alpha);
**/

#[derive(Component, Default)]
pub struct TransformComponent {
    pub previous: TransformState,
    pub current: TransformState,
}

impl TransformComponent {

    /// Construit un transform figé (previous == current) à partir d'une TRS explicite,
    /// pour éviter tout "pop" d'interpolation à la première frame après un spawn
    /// (rotation en degrés, ordre Euler XYZ).
    pub fn from_trs(translation: Vec3, rotation_euler_deg: Vec3, scale: Vec3) -> Self {

        let rotation = Quat::from_euler(
            glam::EulerRot::XYZ,
            rotation_euler_deg.x.to_radians(),
            rotation_euler_deg.y.to_radians(),
            rotation_euler_deg.z.to_radians(),
        );

        let state = TransformState { translation, rotation, scale };

        Self { previous: state, current: state }

    }

    pub fn begin_update(&mut self) {
        self.previous = self.current;
    }

    pub fn interpolate(&self, alpha: f32) -> Mat4 {
        let translation = self.previous.translation.lerp(self.current.translation, alpha);
        let rotation = self.previous.rotation.slerp(self.current.rotation, alpha);
        let scale = self.previous.scale.lerp(self.current.scale, alpha);
        Mat4::from_scale_rotation_translation(scale, rotation, translation)
    }

    pub fn translate(&mut self, translation: Vec3) {
        self.current.translation += translation;
    }

    pub fn rotate(&mut self, rotation: Vec3) {

        let delta = Quat::from_euler(
            glam::EulerRot::XYZ,
            rotation.x.to_radians(),
            rotation.y.to_radians(),
            rotation.z.to_radians(),
        );

        self.current.rotation *= delta;

        //Ou => self.current.rotation = delta * self.current.rotation;
    }

    pub fn scale(&mut self, scale: Vec3) {
        self.current.scale *= scale;
    }

    pub fn scale_uniform(&mut self, scale: f32) {
        self.current.scale *= scale;
    }

    pub fn teleport(&mut self, position: Vec3) {
        self.current.translation = position;
        self.previous.translation = position;
    }

}

#[derive(Clone, Copy)]
pub struct TransformState {
    pub translation: Vec3,
    pub rotation: Quat,
    pub scale: Vec3,
}

impl TransformState {
    pub fn matrix(&self) -> Mat4 {
        Mat4::from_scale_rotation_translation(
            self.scale,
            self.rotation,
            self.translation,
        )
    }
}

impl Default for TransformState {
    fn default() -> Self {
        Self {
            translation: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        }
    }
}