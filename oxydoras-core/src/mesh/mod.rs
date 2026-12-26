//! La forme des objets : des sommets, et des triangles qui les relient.
//!
//! Les formes de base sont déjà écrites : [`Mesh::triangle`], [`Mesh::square`], [`Mesh::cube`] et [`Mesh::sphere`]. Elles tiennent toutes
//! dans un cube d'un mètre de côté, centré sur l'origine : une matrice les place et leur donne leur taille. [`Shape`] en désigne une.
//!
//! Rien ici ne touche au GPU : c'est le `Renderer` qui copie le mesh dans ses buffers.

mod shapes;

pub use shapes::Shape;

use bytemuck::{Pod, Zeroable};
use glam::{Vec2, Vec3};

/// Une forme, dans le repère de [`scene`](crate::scene).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Mesh {
    pub vertices: Vec<Vertex>,

    /// Trois par triangle : chacun est la place d'un sommet dans `vertices`. Vus de devant, les trois sommets tournent dans le sens inverse
    /// des aiguilles d'une montre. Par défaut, un pipeline ne dessine que ce côté.
    pub indices: Vec<u32>,
}

/// Un sommet, tel que le GPU le lit : trois champs qui se suivent, sans trou.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable)]
pub struct Vertex {
    pub position: Vec3,

    /// La direction vers laquelle regarde la surface, de longueur 1. Deux faces qui forment une arête ont donc chacune leurs sommets.
    pub normal: Vec3,

    /// La place dans la texture, comme dans glTF : (0, 0) en haut à gauche, (1, 1) en bas à droite.
    pub uv: Vec2,
}
