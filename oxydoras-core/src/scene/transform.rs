use bevy_ecs::prelude::Component;
use glam::{Mat4, Quat, Vec3};

/// La place d'une entité par rapport à son parent, ou dans le monde si elle n'en a pas. C'est ce que le jeu modifie.
///
/// ```
/// use std::f32::consts::FRAC_PI_2;
/// use oxydoras_core::glam::{Quat, Vec3};
/// use oxydoras_core::scene::Transform;
///
/// let mut turret = Transform::from_translation(Vec3::new(0.0, 2.0, 0.0)).with_scale(Vec3::splat(0.5));
/// turret.rotate(Quat::from_rotation_y(FRAC_PI_2)); // un quart de tour vers la gauche
/// ```
#[derive(Component, Debug, Clone, Copy, PartialEq)]
#[require(PreviousTransform, RenderMatrix)]
pub struct Transform {
    pub translation: Vec3,
    pub rotation: Quat,
    pub scale: Vec3,
}

impl Default for Transform {
    fn default() -> Self {
        Self { translation: Vec3::ZERO, rotation: Quat::IDENTITY, scale: Vec3::ONE }
    }
}

impl Transform {
    pub fn from_translation(translation: Vec3) -> Self {
        Self { translation, ..Default::default() }
    }

    pub fn with_rotation(self, rotation: Quat) -> Self {
        Self { rotation, ..self }
    }

    pub fn with_scale(self, scale: Vec3) -> Self {
        Self { scale, ..self }
    }

    /// Tourne l'entité sur elle-même, autour de ses propres axes.
    pub fn rotate(&mut self, rotation: Quat) {
        // Chaque produit arrondit un peu. Sans `normalize`, des milliers de pas finiraient par déformer l'objet.
        self.rotation = (self.rotation * rotation).normalize();
    }

    /// Du repère de l'entité vers celui de son parent.
    pub fn matrix(&self) -> Mat4 {
        Mat4::from_scale_rotation_translation(self.scale, self.rotation, self.translation)
    }

    /// Entre `self`, à 0, et `next`, à 1.
    pub(super) fn interpolate(&self, next: &Self, factor: f32) -> Self {
        Self {
            translation: self.translation.lerp(next.translation, factor),
            rotation: self.rotation.slerp(next.rotation, factor),
            scale: self.scale.lerp(next.scale, factor),
        }
    }
}

/// Le [`Transform`] au début du dernier pas de simulation, pour afficher l'entité entre deux pas. Ajouté et tenu à jour par le moteur.
#[derive(Component, Debug, Clone, Copy, PartialEq, Default)]
pub struct PreviousTransform(pub(super) Option<Transform>);

impl PreviousTransform {
    /// Oublie d'où vient l'entité : elle s'affiche tout de suite à sa nouvelle place, au lieu d'y glisser. Pour une téléportation.
    pub fn forget(&mut self) {
        self.0 = None;
    }
}

/// Où dessiner l'entité dans la frame en cours, parents et interpolation compris. Ajouté et calculé par le moteur, dans
/// [`Scene::interpolate`](super::Scene::interpolate).
///
/// Ne sert qu'au rendu : sa valeur dépend du nombre d'images par seconde. Un système qui veut la place d'une entité dans le monde la
/// demande à [`WorldTransforms`](super::WorldTransforms).
#[derive(Component, Debug, Clone, Copy, PartialEq, Default)]
pub struct RenderMatrix(pub(super) Mat4);

impl RenderMatrix {
    pub fn world_from_entity(&self) -> Mat4 {
        self.0
    }
}
