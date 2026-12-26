use bevy_ecs::prelude::Component;
use glam::Vec3;

use crate::mesh::Shape;
use crate::scene::Transform;

/// À quoi ressemble une entité. Sans ce composant, elle n'est pas dessinée : elle peut n'être qu'un point d'attache pour ses enfants.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
#[require(Transform)]
pub struct Appearance {
    pub shape: Shape,

    /// Rouge, vert, bleu, de 0 à 1.
    pub color: Vec3,
}

impl Appearance {
    pub fn new(shape: Shape, color: Vec3) -> Self {
        Self { shape, color }
    }
}

/// Cache l'entité et tous ses descendants. Elle continue de vivre : ses systèmes tournent, et elle réapparaît à sa place quand on enlève ce
/// composant.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Hidden;
