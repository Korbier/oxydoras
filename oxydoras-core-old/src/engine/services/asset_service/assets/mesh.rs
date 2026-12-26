use glam::{UVec4, Vec2, Vec3, Vec4};
use crate::engine::services::asset_service::handles::MaterialHandle;

#[derive(Default)]
pub struct Mesh {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    pub material_handle: Option<MaterialHandle>,
    /// Centre local utilisé pour trier les meshes transparents de l'arrière vers l'avant.
    pub local_center: Vec3,
}

impl Mesh {

    pub fn new(material_handle: MaterialHandle) -> Mesh {
        Mesh::default().with_material_index(material_handle)
    }

    pub fn with_vertices(mut self, vertices: &[Vertex]) -> Self {
        self.vertices.extend_from_slice(vertices);
        self.update_local_center();
        self
    }

    pub fn with_vertices_vec(mut self, vertices: Vec<Vertex>) -> Self {
        self.vertices.extend(vertices);
        self.update_local_center();
        self
    }

    pub fn with_indices(mut self, indices: &[u32]) -> Self {
        self.indices.extend_from_slice(indices);
        self
    }

    pub fn with_indices_vec(mut self, indices: Vec<u32>) -> Self {
        self.indices.extend(indices);
        self
    }

    pub fn with_material_index(mut self, material_index: MaterialHandle) -> Self {
        self.material_handle = Some(material_index);
        self
    }

    fn update_local_center(&mut self) {
        self.local_center = if self.vertices.is_empty() {
            Vec3::ZERO
        } else {
            self.vertices.iter()
                .fold(Vec3::ZERO, |sum, vertex| sum + vertex.position.truncate())
                / self.vertices.len() as f32
        };
    }

}

#[repr(C)]
#[derive(Default, Copy, Clone)]
pub struct Vertex {
    pub position: Vec4,
    pub normal: Vec4,
    pub texture: Vec4,
    pub tangent: Vec4,
    /// Indices dans `Skin::joints` des 4 joints qui influencent ce sommet (`JOINTS_0`).
    pub joints: UVec4,
    /// Poids associés (`WEIGHTS_0`), de somme 1. Tous nuls : le sommet n'est pas skinné.
    pub weights: Vec4,
}

impl Vertex {

    pub fn new(position: Vec3, texture: Vec2, normal: Vec3) -> Self {
        Self {
            position: Vec4::new(position.x, position.y, position.z, 0.0),
            texture: Vec4::new(texture.x, texture.y, 0.0, 0.0),
            normal: Vec4::new(normal.x, normal.y, normal.z, 0.0),
            tangent: Vec4::ZERO,
            joints: UVec4::ZERO,
            weights: Vec4::ZERO,
        }
    }

    pub fn from_float(x: f32, y: f32, z: f32, u: f32, v: f32, n_x: f32, n_y: f32, n_z: f32) -> Self {
        Self {
            position: Vec4::new(x, y, z, 0.0),
            texture: Vec4::new(u, v, 0.0, 0.0),
            normal: Vec4::new(n_x, n_y, n_z, 0.0),
            tangent: Vec4::ZERO,
            joints: UVec4::ZERO,
            weights: Vec4::ZERO,
        }
    }

    pub fn from_slice(position: [f32; 3], texture: [f32; 2], normal: [f32; 3], tangent: [f32; 4]) -> Self {
        Self {
            position: Vec4::new(position[0], position[1], position[2], 0.0),
            texture: Vec4::new(texture[0], texture[1], 0.0, 0.0),
            normal: Vec4::new(normal[0], normal[1], normal[2], 0.0),
            tangent: Vec4::new(tangent[0], tangent[1], tangent[2], tangent[3]),
            joints: UVec4::ZERO,
            weights: Vec4::ZERO,
        }

    }

    pub fn with_position(mut self, position: Vec3) -> Self {
        self.position = Vec4::new(position.x, position.y, position.z, 0.0);
        self
    }

    pub fn with_texture(mut self, texture: Vec2) -> Self {
        self.texture = Vec4::new(texture.x, texture.y, 0.0, 0.0);
        self
    }

    pub fn with_normal(mut self, normal: Vec3) -> Self {
        self.normal = Vec4::new(normal.x, normal.y, normal.z, 0.0);
        self
    }

    pub fn with_tangent(mut self, tangent: Vec4) -> Self {
        self.tangent = tangent;
        self
    }

    pub fn with_skin(mut self, joints: [u16; 4], weights: [f32; 4]) -> Self {
        self.joints = UVec4::new(joints[0] as u32, joints[1] as u32, joints[2] as u32, joints[3] as u32);
        self.weights = Vec4::from_array(weights);
        self
    }

}
