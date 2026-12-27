use bevy_ecs::prelude::Component;

use crate::rendering::asset::{Handle, Material};
use crate::rendering::mesh::Mesh;
use crate::scene::Transform;

/// À quoi ressemble une entité. Sans ce composant, elle n'est pas dessinée : elle peut n'être qu'un point d'attache pour ses enfants.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
#[require(Transform)]
pub struct Appearance {
    /// Donné par [`Meshes`](crate::rendering::asset::Meshes).
    pub mesh: Handle<Mesh>,

    /// Donné par [`Materials`](crate::rendering::asset::Materials). Le changer là-bas change toutes les entités qui le portent.
    pub material: Handle<Material>,
}

impl Appearance {
    pub fn new(mesh: Handle<Mesh>, material: Handle<Material>) -> Self {
        Self { mesh, material }
    }
}

/// Cache l'entité et tous ses descendants. Elle continue de vivre : ses systèmes tournent, et elle réapparaît à sa place quand on enlève ce
/// composant.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Hidden;
