//! La forme des objets : des sommets, et des triangles qui les relient.
//!
//! Les formes de base sont déjà écrites : [`Mesh::triangle`], [`Mesh::square`], [`Mesh::cube`] et [`Mesh::sphere`]. Elles tiennent toutes
//! dans un cube d'un mètre de côté, centré sur l'origine : une matrice les place et leur donne leur taille. [`Shape`] en désigne une.
//!
//! [`Mesh::terrain`] crée un sol à la taille voulue, à partir de la hauteur donnée par le jeu.
//!
//! Rien ici ne touche au GPU. Pour dessiner un mesh, le donner à [`Meshes`](crate::rendering::asset::Meshes).

mod joints;
mod shapes;
mod tangents;

pub use joints::VertexJoints;
pub use shapes::Shape;

use bytemuck::{Pod, Zeroable};
use glam::{Vec2, Vec3, Vec4};
use crate::error::CoreError;

/// Une forme, dans le repère de [`scene`](crate::scene).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Mesh {
    pub vertices: Vec<Vertex>,

    /// Trois par triangle : chacun est la place d'un sommet dans `vertices`. Vus de devant, les trois sommets tournent dans le sens inverse
    /// des aiguilles d'une montre. Par défaut, un pipeline ne dessine que ce côté.
    pub indices: Vec<u32>,

    /// Les os que suit chaque sommet, dans le même ordre que `vertices`. Vide pour un mesh rigide, soit presque tous : finir par
    /// `..Default::default()`. L'entité qui montre ce mesh porte alors aussi un [`Skeleton`](crate::scene::Skeleton).
    pub joints: Vec<VertexJoints>,
}

impl Mesh {
    /// La place qu'il prend sur le GPU, en octets.
    pub(crate) fn size(&self) -> u64 {
        (size_of_val(&self.vertices[..]) + size_of_val(&self.indices[..]) + size_of_val(&self.joints[..])) as u64
    }

    /// Le nombre d'os que son squelette doit avoir, au moins.
    pub(crate) fn joint_count(&self) -> u32 {
        self.joints.iter().flat_map(VertexJoints::joints).max().map_or(0, |last| u32::from(last) + 1)
    }

    /// Refuse un mesh que le GPU ne pourrait pas dessiner. [`Meshes::add`](crate::rendering::asset::Meshes::add) l'appelle.
    pub fn validate(&self) -> Result<(), CoreError> {
        let invalid = |reason: String| Err(CoreError::MeshInvalid { reason });
        if self.indices.is_empty() {
            return invalid("aucun triangle".to_string());
        }
        if !self.indices.len().is_multiple_of(3) {
            return invalid(format!("{} indices : il en faut trois par triangle", self.indices.len()));
        }
        if !self.joints.is_empty() && self.joints.len() != self.vertices.len() {
            return invalid(format!("les os de {} sommets sur {}", self.joints.len(), self.vertices.len()));
        }
        match self.indices.iter().find(|index| **index as usize >= self.vertices.len()) {
            Some(index) => invalid(format!("l'indice {index} dépasse les {} sommets, numérotés à partir de 0", self.vertices.len())),
            None => Ok(()),
        }
    }
}

/// Un sommet, tel que le GPU le lit : quatre champs qui se suivent, sans trou. Finir par `..Default::default()` laisse le moteur
/// calculer la tangente.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Pod, Zeroable)]
pub struct Vertex {
    pub position: Vec3,

    /// La direction vers laquelle regarde la surface, de longueur 1. Deux faces qui forment une arête ont donc chacune leurs sommets.
    pub normal: Vec3,

    /// La place dans la texture, comme dans glTF : (0, 0) en haut à gauche, (1, 1) en bas à droite.
    pub uv: Vec2,

    /// La direction de la droite de la texture, posée sur la surface : une normal map en a besoin. De longueur 1 dans `x`, `y` et `z`. `w` vaut 1,
    /// ou -1 si la texture est vue comme dans un miroir. Le shader en déduit la direction du haut de la texture : `cross(normal, tangent.xyz) *
    /// tangent.w`.
    ///
    /// Zéro par défaut. S'il en manque une, [`Meshes::add`](crate::rendering::asset::Meshes::add) les
    /// [calcule](Mesh::compute_tangents) toutes.
    pub tangent: Vec4,
}
