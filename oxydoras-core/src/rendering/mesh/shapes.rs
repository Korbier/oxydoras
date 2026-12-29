use std::f32::consts::{PI, TAU};

use glam::{Vec2, Vec3, Vec4};
use serde::Deserialize;
use crate::rendering::mesh::{Mesh, Vertex};

/// Une des formes de base. [`Meshes::shape`](crate::rendering::asset::Meshes::shape) en donne le handle, à mettre dans une entité.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Shape {
    Triangle,
    Square,
    Cube,
    Sphere,
}

impl Shape {
    /// Dans l'ordre de l'enum : `ALL[shape as usize]` est `shape`.
    pub const ALL: [Shape; 4] = [Shape::Triangle, Shape::Square, Shape::Cube, Shape::Sphere];

    pub fn mesh(self) -> Mesh {
        match self {
            Shape::Triangle => Mesh::triangle(),
            Shape::Square => Mesh::square(),
            Shape::Cube => Mesh::cube(),
            Shape::Sphere => Mesh::sphere(16),
        }
    }
}

impl Mesh {
    /// Un triangle d'un mètre de large et de haut, tourné vers +Z. Ses sommets, dans l'ordre : en haut, à gauche, à droite.
    pub fn triangle() -> Self {
        let vertex = |x, y| Vertex { position: Vec3::new(x, y, 0.0), normal: Vec3::Z, uv: Vec2::new(x + 0.5, 0.5 - y), ..Default::default() };
        Self {
            vertices: vec![vertex(0.0, 0.5), vertex(-0.5, -0.5), vertex(0.5, -0.5)],
            indices: vec![0, 1, 2],
            ..Default::default()
        }
    }

    /// Un carré d'un mètre de côté, tourné vers +Z.
    pub fn square() -> Self {
        let mut mesh = Self::default();
        mesh.push_square(Vec3::ZERO, Vec3::Z, Vec3::Y);
        mesh
    }

    /// Un cube d'un mètre de côté. Chaque face montre la texture entière.
    pub fn cube() -> Self {
        let mut mesh = Self::default();
        // Le haut de la texture suit le haut du monde sur les côtés. Le dessus et le dessous prolongent la face avant.
        for (normal, up) in [(Vec3::X, Vec3::Y), (Vec3::NEG_X, Vec3::Y), (Vec3::Y, Vec3::NEG_Z), (Vec3::NEG_Y, Vec3::Z), (Vec3::Z, Vec3::Y), (Vec3::NEG_Z, Vec3::Y)] {
            mesh.push_square(normal / 2.0, normal, up);
        }
        mesh
    }

    /// Une sphère d'un mètre de diamètre, découpée comme un globe : `rings` bandes entre les deux pôles, et deux fois plus de fuseaux.
    /// Avec 16, elle paraît déjà ronde. Le minimum est 2.
    ///
    /// La texture en fait le tour, comme une carte du monde. Son centre est tourné vers +Z.
    pub fn sphere(rings: u32) -> Self {
        let rings = rings.max(2);
        let sectors = rings * 2;
        let mut mesh = Self::default();

        // Le dernier fuseau rejoint le premier au même endroit, mais à l'autre bord de la texture : il lui faut ses propres sommets.
        for ring in 0..=rings {
            for sector in 0..=sectors {
                let uv = Vec2::new(sector as f32 / sectors as f32, ring as f32 / rings as f32);
                let (longitude_sin, longitude_cos) = (uv.x * TAU - PI).sin_cos();
                let (ring_radius, height) = (uv.y * PI).sin_cos();
                let normal = Vec3::new(ring_radius * longitude_sin, height, ring_radius * longitude_cos);
                mesh.vertices.push(Vertex { position: normal / 2.0, normal, uv, ..Default::default() });
            }
        }

        for ring in 0..rings {
            for sector in 0..sectors {
                let top_left = ring * (sectors + 1) + sector;
                let bottom_left = top_left + sectors + 1;
                // À chaque pôle, un des côtés du carré se réduit à un point : il ne reste qu'un triangle.
                if ring != rings - 1 {
                    mesh.indices.extend([top_left, bottom_left, bottom_left + 1]);
                }
                if ring != 0 {
                    mesh.indices.extend([top_left, bottom_left + 1, top_left + 1]);
                }
            }
        }
        mesh
    }

    /// Un terrain carré, posé à plat et centré sur l'origine. `size` est sa largeur en mètres, et `cells` le nombre de carrés qui le découpent
    /// dans chaque sens, au moins 1. `height` donne la hauteur du sol à partir de x et z.
    ///
    /// La texture le couvre une seule fois. Vue d'en haut, son haut est vers -Z.
    ///
    /// ```
    /// use oxydoras_core::rendering::mesh::Mesh;
    ///
    /// let hills = Mesh::terrain(20.0, 100, |x, z| (x * 0.5).sin() * (z * 0.4).cos());
    /// ```
    pub fn terrain(size: f32, cells: u32, height: impl Fn(f32, f32) -> f32) -> Self {
        let cells = cells.max(1);
        // La pente se mesure juste à côté du sommet, bien plus près que le sommet voisin.
        let step = size / cells as f32 / 20.0;
        let mut mesh = Self::default();

        for row in 0..=cells {
            for column in 0..=cells {
                let uv = Vec2::new(column as f32, row as f32) / cells as f32;
                let (x, z) = ((uv.x - 0.5) * size, (uv.y - 0.5) * size);
                let slope_x = (height(x + step, z) - height(x - step, z)) / (2.0 * step);
                let slope_z = (height(x, z + step) - height(x, z - step)) / (2.0 * step);
                mesh.vertices.push(Vertex {
                    position: Vec3::new(x, height(x, z), z),
                    normal: Vec3::new(-slope_x, 1.0, -slope_z).normalize(),
                    uv,
                    // La droite de la texture est vers +X, en suivant la pente. La donner ici évite un long calcul pour un grand terrain.
                    tangent: Vec4::new(1.0, slope_x, 0.0, 0.0).normalize().with_w(1.0),
                });
            }
        }

        for row in 0..cells {
            for column in 0..cells {
                let far = row * (cells + 1) + column;
                let near = far + cells + 1;
                mesh.indices.extend([far, near, near + 1, near + 1, far + 1, far]);
            }
        }
        mesh
    }

    /// Ajoute un carré d'un mètre de côté. `up` est la direction du haut de la texture.
    fn push_square(&mut self, center: Vec3, normal: Vec3, up: Vec3) {
        let right = up.cross(normal);
        let first = self.vertices.len() as u32;
        let vertex = |x: f32, y: f32| Vertex { position: center + right * x + up * y, normal, uv: Vec2::new(x + 0.5, 0.5 - y), ..Default::default() };
        self.vertices.extend([vertex(-0.5, -0.5), vertex(0.5, -0.5), vertex(0.5, 0.5), vertex(-0.5, 0.5)]);
        self.indices.extend([0, 1, 2, 2, 3, 0].map(|index| first + index));
    }
}
