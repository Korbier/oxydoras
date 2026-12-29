use std::sync::Arc;
use bevy_ecs::prelude::{Component, Entity};
use glam::Mat4;

/// Les os qui déforment un mesh. Sur la même entité que son [`Appearance`](crate::scene::Appearance).
///
/// Un os est une entité ordinaire : une animation, ou le jeu, la déplace avec son `Transform`, et la peau suit. [`Model::spawn`](crate::scene::Model::spawn)
/// crée tout cela pour un modèle qui a un squelette. Se clone sans rien copier : les morceaux d'un même personnage partagent le leur.
///
/// Chaque sommet du mesh cite ses os par leur place dans la liste : voir [`VertexJoints`](crate::rendering::mesh::VertexJoints).
#[derive(Component, Debug, Clone)]
pub struct Skeleton(pub(super) Arc<[Joint]>);

/// Un os, dans un [`Skeleton`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Joint {
    pub entity: Entity,
    /// Du repère du mesh vers celui de l'os, au moment où la peau lui a été attachée. En général, l'inverse de la place de l'os dans la pose de départ :
    /// les deux s'annulent alors, et la peau ne bouge que si l'os bouge.
    pub joint_from_mesh: Mat4,
}

impl Skeleton {
    pub fn new(joints: impl IntoIterator<Item = Joint>) -> Self {
        Self(joints.into_iter().collect())
    }

    pub fn joints(&self) -> &[Joint] {
        &self.0
    }
}
