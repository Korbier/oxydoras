use glam::{Mat4, Quat, Vec3};
use crate::engine::services::asset_service::handles::MeshHandle;

/// Hiérarchie de nœuds d'un modèle glTF.
///
/// Les indices de `nodes` sont ceux de `gltf.nodes()`, ce qui permet de les relier directement
/// à `AnimationChannel::target_node`.
#[derive(Default)]
pub struct NodeTree {
    pub nodes: Vec<ModelNode>,
    /// Nœuds racines de la scène glTF par défaut.
    pub roots: Vec<usize>,
}

/// Transform locale (TRS) d'un nœud à un instant donné.
#[derive(Copy, Clone)]
pub struct NodePose {
    pub translation: Vec3,
    pub rotation: Quat,
    pub scale: Vec3,
}

impl NodePose {

    pub fn matrix(&self) -> Mat4 {
        Mat4::from_scale_rotation_translation(self.scale, self.rotation, self.translation)
    }

}

pub struct ModelNode {
    pub name: Option<String>,
    pub parent: Option<usize>,
    pub children: Vec<usize>,
    pub translation: Vec3,
    pub rotation: Quat,
    pub scale: Vec3,
    /// Meshes (une entrée par primitive glTF) attachés à ce nœud.
    pub meshes: Vec<MeshHandle>,
    /// Indice dans `Model::skins` du skin appliqué aux meshes de ce nœud.
    pub skin: Option<usize>,
}

impl ModelNode {

    pub fn local_matrix(&self) -> Mat4 {
        Mat4::from_scale_rotation_translation(self.scale, self.rotation, self.translation)
    }

}

impl NodeTree {

    /// Pose de repos : transforms locales telles que définies dans le glTF.
    pub fn rest_pose(&self) -> Vec<NodePose> {
        self.nodes.iter().map(|node| NodePose {
            translation: node.translation,
            rotation: node.rotation,
            scale: node.scale,
        }).collect()
    }

    /// Matrices monde de tous les nœuds pour une pose donnée (parents avant enfants).
    /// Les nœuds non atteignables depuis les racines gardent la matrice identité.
    pub fn world_matrices(&self, pose: &[NodePose]) -> Vec<Mat4> {
        let mut matrices = vec![Mat4::IDENTITY; self.nodes.len()];
        let mut stack: Vec<(usize, Mat4)> = self.roots.iter().map(|&root| (root, Mat4::IDENTITY)).collect();

        while let Some((index, parent_matrix)) = stack.pop() {
            let matrix = parent_matrix * pose[index].matrix();
            matrices[index] = matrix;
            stack.extend(self.nodes[index].children.iter().map(|&child| (child, matrix)));
        }

        matrices
    }

    /// Matrice monde du nœud : produit des matrices locales de ses ancêtres jusqu'à lui.
    pub fn world_matrix(&self, index: usize) -> Mat4 {
        let node = &self.nodes[index];
        match node.parent {
            Some(parent) => self.world_matrix(parent) * node.local_matrix(),
            None => node.local_matrix(),
        }
    }

}
