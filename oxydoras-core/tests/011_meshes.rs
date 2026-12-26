//! Exemple : créer les formes de base, et ce qu'un `Renderer` peut en attendre.

use std::collections::HashSet;

use oxydoras_core::glam::{IVec3, Vec2, Vec3};
use oxydoras_core::mesh::{Mesh, Vertex};

fn shapes() -> [(&'static str, Mesh); 5] {
    [("triangle", Mesh::triangle()), ("square", Mesh::square()), ("cube", Mesh::cube()), ("sphere(2)", Mesh::sphere(2)), ("sphere(16)", Mesh::sphere(16))]
}

fn triangles(mesh: &Mesh) -> impl Iterator<Item = [Vertex; 3]> {
    mesh.indices.as_chunks::<3>().0.iter().map(|triangle| triangle.map(|index| mesh.vertices[index as usize]))
}

/// Le sommet placé à cet endroit et tourné dans cette direction.
fn vertex_at(mesh: &Mesh, position: Vec3, normal: Vec3) -> Vertex {
    *mesh.vertices.iter().find(|vertex| vertex.position.abs_diff_eq(position, 1e-5) && vertex.normal.abs_diff_eq(normal, 1e-5)).expect("aucun sommet à cet endroit")
}

#[test]
fn creates_the_basic_shapes() {
    let sizes = shapes().map(|(name, mesh)| (name, mesh.vertices.len(), mesh.indices.len() / 3));
    // Un cube a 24 sommets et non 8 : à chaque coin se touchent trois faces, qui ne regardent pas dans la même direction.
    assert_eq!(sizes, [("triangle", 3, 1), ("square", 4, 2), ("cube", 24, 12), ("sphere(2)", 15, 8), ("sphere(16)", 561, 960)]);

    for (name, mesh) in shapes() {
        assert_eq!(mesh.indices.len() % 3, 0, "{name}");
        let min = mesh.vertices.iter().map(|vertex| vertex.position).reduce(Vec3::min).unwrap();
        let max = mesh.vertices.iter().map(|vertex| vertex.position).reduce(Vec3::max).unwrap();
        let depth = if ["triangle", "square"].contains(&name) { 0.0 } else { 0.5 };
        assert!(max.abs_diff_eq(Vec3::new(0.5, 0.5, depth), 1e-5) && min.abs_diff_eq(-max, 1e-5), "{name} va de {min} à {max}");
    }
}

#[test]
fn shows_the_front_of_every_triangle() {
    for (name, mesh) in shapes() {
        for [a, b, c] in triangles(&mesh) {
            // Ce vecteur sort du côté où les sommets tournent dans le sens inverse des aiguilles d'une montre.
            let front = (b.position - a.position).cross(c.position - a.position);
            assert!(front.length() > 1e-4, "{name} : un triangle est réduit à un trait");
            for vertex in [a, b, c] {
                assert!(vertex.normal.is_normalized(), "{name}");
                assert!(front.dot(vertex.normal) > 0.0, "{name} : un triangle tourne le dos à sa normale");
            }
        }
    }
    // Sur les volumes, les normales vont vers l'extérieur.
    for mesh in [Mesh::cube(), Mesh::sphere(8)] {
        assert!(mesh.vertices.iter().all(|vertex| vertex.position.dot(vertex.normal) > 0.0));
    }
}

#[test]
fn leaves_no_hole_in_the_volumes() {
    for (name, mesh) in [("cube", Mesh::cube()), ("sphere", Mesh::sphere(16))] {
        // Sur une surface fermée, chaque arête sert à deux triangles, qui la parcourent en sens opposés.
        let place = |vertex: Vertex| -> IVec3 { (vertex.position * 10_000.0).round().as_ivec3() };
        let mut edges = HashSet::new();
        for [a, b, c] in triangles(&mesh) {
            for (from, to) in [(a, b), (b, c), (c, a)] {
                assert!(edges.insert((place(from), place(to))), "{name} : deux triangles se superposent");
            }
        }
        assert!(edges.iter().all(|(from, to)| edges.contains(&(*to, *from))), "{name} : il manque un triangle");
    }
}

#[test]
fn keeps_the_textures_upright() {
    let near = |actual: Vec2, expected: Vec2| assert!(actual.abs_diff_eq(expected, 1e-5), "{actual} au lieu de {expected}");

    // Vu de devant, le coin en haut à gauche montre le coin en haut à gauche de la texture.
    near(vertex_at(&Mesh::square(), Vec3::new(-0.5, 0.5, 0.0), Vec3::Z).uv, Vec2::ZERO);
    near(vertex_at(&Mesh::cube(), Vec3::new(-0.5, 0.5, 0.5), Vec3::Z).uv, Vec2::ZERO);
    // La face droite du cube, vue de la droite : son bord gauche touche la face avant.
    near(vertex_at(&Mesh::cube(), Vec3::new(0.5, 0.5, 0.5), Vec3::X).uv, Vec2::ZERO);
    near(vertex_at(&Mesh::triangle(), Vec3::new(0.5, -0.5, 0.0), Vec3::Z).uv, Vec2::ONE);

    let sphere = Mesh::sphere(16);
    near(vertex_at(&sphere, Vec3::Z / 2.0, Vec3::Z).uv, Vec2::new(0.5, 0.5));
    near(vertex_at(&sphere, Vec3::X / 2.0, Vec3::X).uv, Vec2::new(0.75, 0.5));
}

#[test]
fn gives_the_gpu_its_bytes() {
    // La disposition à décrire au pipeline : huit nombres de 32 bits par sommet, position, normale, puis uv.
    let mesh = Mesh::triangle();
    assert_eq!(size_of::<Vertex>(), 32);
    let numbers: Vec<f32> = mesh.vertices.iter().flat_map(|vertex| [vertex.position.to_array().as_slice(), &vertex.normal.to_array(), &vertex.uv.to_array()].concat()).collect();
    assert_eq!(numbers[..8], [0.0, 0.5, 0.0, 0.0, 0.0, 1.0, 0.5, 0.0]);
}
