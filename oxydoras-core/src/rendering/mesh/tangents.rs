use std::collections::HashMap;

use bevy_mikktspace::{Geometry, TangentSpace, generate_tangents};
use glam::{Vec3, Vec4};
use crate::rendering::mesh::{Mesh, Vertex};

impl Mesh {
    /// Calcule la [tangente](Vertex::tangent) de chaque sommet, à partir de sa normale et de ses coordonnées de texture. Le mesh doit être valide.
    ///
    /// [`Meshes::add`](crate::rendering::asset::Meshes::add) l'appelle si un sommet n'en a pas : le jeu n'a à le faire que s'il change des
    /// sommets qui en ont déjà.
    ///
    /// Compter environ 2 ms pour 1 000 triangles, ou 15 sans optimisation (`cargo run` sans `--release`).
    ///
    /// Un sommet peut être dédoublé, là où deux triangles voisins posent la texture dans deux sens différents. C'est le cas d'un visage dont les
    /// deux moitiés montrent la même demi-texture.
    ///
    /// La méthode est MikkTSpace, celle de Blender. Une normal map est écrite par rapport aux tangentes du logiciel qui l'a créée : en calculer
    /// d'autres ici ferait apparaître des coutures.
    pub fn compute_tangents(&mut self) {
        let mut corners = Corners { mesh: self, tangents: vec![Vec4::ZERO; self.indices.len()] };
        // Sans erreur possible dans cette version. Un coin sans réponse garde une tangente nulle, remplacée plus bas.
        _ = generate_tangents(&mut corners);
        let tangents = corners.tangents;

        self.vertices.iter_mut().for_each(|vertex| vertex.tangent = Vec4::ZERO);
        let mut copies = HashMap::new();
        for (index, tangent) in self.indices.iter_mut().zip(tangents) {
            let vertex = &mut self.vertices[*index as usize];
            let tangent = usable(tangent, vertex.normal);
            if vertex.tangent == Vec4::ZERO {
                vertex.tangent = tangent;
            } else if vertex.tangent != tangent {
                let copy = Vertex { tangent, ..*vertex };
                *index = *copies.entry((*index, tangent.to_array().map(f32::to_bits))).or_insert_with(|| {
                    self.vertices.push(copy);
                    if !self.joints.is_empty() {
                        self.joints.push(self.joints[*index as usize]);
                    }
                    self.vertices.len() as u32 - 1
                });
            }
        }
        // Il reste ceux qu'aucun triangle n'utilise.
        for vertex in self.vertices.iter_mut().filter(|vertex| vertex.tangent == Vec4::ZERO) {
            vertex.tangent = usable(Vec4::ZERO, vertex.normal);
        }
    }

    pub(crate) fn has_tangents(&self) -> bool {
        self.vertices.iter().all(|vertex| vertex.tangent != Vec4::ZERO)
    }
}

/// Sans coordonnées de texture, la surface n'a pas de « droite de l'image » : une direction quelconque dans la surface convient.
fn usable(tangent: Vec4, normal: Vec3) -> Vec4 {
    let normal = normal.try_normalize().unwrap_or(Vec3::Z);
    let in_surface = tangent.truncate().reject_from_normalized(normal);
    if in_surface.length_squared() > 1e-6 { tangent } else { normal.any_orthonormal_vector().extend(1.0) }
}

/// Les triangles, tels que MikkTSpace les lit. Il donne une tangente par coin de triangle, et non par sommet.
struct Corners<'a> {
    mesh: &'a Mesh,
    tangents: Vec<Vec4>,
}

impl Corners<'_> {
    fn vertex(&self, triangle: usize, corner: usize) -> &Vertex {
        &self.mesh.vertices[self.mesh.indices[triangle * 3 + corner] as usize]
    }
}

impl Geometry for Corners<'_> {
    fn num_faces(&self) -> usize {
        self.mesh.indices.len() / 3
    }

    fn num_vertices_of_face(&self, _triangle: usize) -> usize {
        3
    }

    fn position(&self, triangle: usize, corner: usize) -> [f32; 3] {
        self.vertex(triangle, corner).position.into()
    }

    fn normal(&self, triangle: usize, corner: usize) -> [f32; 3] {
        self.vertex(triangle, corner).normal.into()
    }

    fn tex_coord(&self, triangle: usize, corner: usize) -> [f32; 2] {
        self.vertex(triangle, corner).uv.into()
    }

    fn set_tangent(&mut self, tangent_space: Option<TangentSpace>, triangle: usize, corner: usize) {
        if let Some(space) = tangent_space {
            let [x, y, z, sign] = space.tangent_encoded();
            // Pour lui, les coordonnées de texture montent. Ici, comme dans glTF, elles descendent : le signe s'inverse.
            self.tangents[triangle * 3 + corner] = Vec4::new(x, y, z, -sign);
        }
    }
}
