use std::collections::{HashMap, HashSet};
use glam::{Mat4, Vec3};
use crate::common::error::CoreError;
use crate::engine::services::asset_service::assets::animation::AnimationClip;
use crate::engine::services::asset_service::assets::node_tree::NodeTree;
use crate::engine::services::asset_service::assets::skin::Skin;
use crate::engine::services::asset_service::handles::MeshHandle;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeshDrawRange {
    pub first_index: u32,
    pub vertex_offset: i32,
    pub index_count: u32,
    pub local_center: Vec3,
}

pub struct Model {
    pub filename: Option<String>,
    pub meshes: Vec<MeshHandle>,
    pub mesh_draw_ranges: HashMap<MeshHandle, MeshDrawRange>,
    pub animations: Vec<AnimationClip>,
    pub skins: Vec<Skin>,
    pub node_tree: NodeTree,
}

impl Model {

    pub fn new(meshes: Vec<MeshHandle>) -> Model {
        Model {
            filename: None,
            meshes,
            mesh_draw_ranges: HashMap::new(),
            animations: Vec::new(),
            skins: Vec::new(),
            node_tree: NodeTree::default(),
        }
    }

    pub fn with_filename(meshes: Vec<MeshHandle>, filename: String) -> Model {
        Model {
            filename: Some(filename),
            meshes,
            mesh_draw_ranges: HashMap::new(),
            animations: Vec::new(),
            skins: Vec::new(),
            node_tree: NodeTree::default(),
        }
    }

    pub fn with_skins(mut self, skins: Vec<Skin>) -> Self {
        self.skins = skins;
        self
    }

    pub fn with_animations(mut self, animations: Vec<AnimationClip>) -> Self {
        self.animations = animations;
        self
    }

    pub fn with_node_tree(mut self, node_tree: NodeTree) -> Self {
        self.node_tree = node_tree;
        self
    }

    pub fn with_mesh_draw_range(
        mut self,
        mesh: MeshHandle,
        draw_range: MeshDrawRange,
    ) -> Result<Self, CoreError> {
        if !self.meshes.contains(&mesh) {
            return Err(CoreError::GenericError(format!(
                "Mesh draw range references a mesh not present in the model: {mesh}"
            )));
        }
        self.mesh_draw_ranges.insert(mesh, draw_range);
        Ok(self)
    }

    /// Matrices de joints de chaque skin (même ordre que `Model::skins`, puis que `Skin::joints`).
    ///
    /// `joint_matrix = monde(joint) * inverse_bind`: elle amène un sommet de l'espace du mesh à sa position
    /// déformée, dans l'espace du modèle. La formule glTF complète multiplie aussi par l'inverse de la matrice
    /// du nœud portant le mesh, mais cette matrice est ensuite réappliquée au dessin : les deux s'annulent.
    /// Un mesh skinné doit donc être dessiné **sans** sa matrice de nœud.
    ///
    /// `node_matrices` est une pose animée (matrices monde indexées comme les nœuds) ; sans elle, pose de repos.
    pub fn skin_joint_matrices(&self, node_matrices: Option<&[Mat4]>) -> Vec<Vec<Mat4>> {
        if self.skins.is_empty() {
            return Vec::new();
        }

        let rest_matrices;
        let world = match node_matrices {
            Some(matrices) => matrices,
            None => {
                rest_matrices = self.node_tree.world_matrices(&self.node_tree.rest_pose());
                &rest_matrices
            }
        };

        self.skins.iter().map(|skin| {
            skin.joints.iter().zip(&skin.inverse_bind_matrices).map(|(&joint, inverse_bind)| {
                world.get(joint).copied().unwrap_or(Mat4::IDENTITY) * *inverse_bind
            }).collect()
        }).collect()
    }

    /// Meshes du modèle avec leur matrice monde relative au modèle (hiérarchie de nœuds appliquée).
    /// `node_matrices` est une pose animée (matrices monde indexées comme les nœuds) ; sans elle, la pose de repos est utilisée.
    /// Les meshes rattachés à aucun nœud utilisent la matrice identité, de même que les meshes skinnés :
    /// leurs sommets sont déjà placés par les matrices de joints (voir `skin_joint_matrices`).
    pub fn mesh_transforms(&self, node_matrices: Option<&[Mat4]>) -> Vec<MeshInstance> {
        let mut instances = Vec::with_capacity(self.meshes.len());
        self.mesh_transforms_into(node_matrices, &mut instances);
        instances
    }

    /// Remplit un buffer réutilisable avec les meshes du modèle et leurs transformations.
    pub fn mesh_transforms_into(&self, node_matrices: Option<&[Mat4]>, instances: &mut Vec<MeshInstance>) {

        instances.clear();

        if self.node_tree.nodes.is_empty() {
            instances.reserve(self.meshes.len());
            instances.extend(self.meshes.iter().map(|&mesh| MeshInstance {
                mesh,
                transform: Mat4::IDENTITY,
                skin: None,
                draw_range: self.mesh_draw_ranges.get(&mesh).copied(),
            }));
            return;
        }

        let mut attached = HashSet::with_capacity(self.meshes.len());

        for (index, node) in self.node_tree.nodes.iter().enumerate() {
            if node.meshes.is_empty() {
                continue;
            }
            // Un indice de skin hors limites est ignoré : le mesh est alors dessiné comme un mesh statique.
            let skin = node.skin.filter(|&skin| skin < self.skins.len());
            let world = match skin {
                Some(_) => Mat4::IDENTITY,
                None => match node_matrices.and_then(|matrices| matrices.get(index)) {
                    Some(matrix) => *matrix,
                    None => self.node_tree.world_matrix(index),
                },
            };
            for mesh in &node.meshes {
                attached.insert(*mesh);
                instances.push(MeshInstance {
                    mesh: *mesh,
                    transform: world,
                    skin,
                    draw_range: self.mesh_draw_ranges.get(mesh).copied(),
                });
            }
        }

        for mesh in &self.meshes {
            if !attached.contains(mesh) {
                instances.push(MeshInstance {
                    mesh: *mesh,
                    transform: Mat4::IDENTITY,
                    skin: None,
                    draw_range: self.mesh_draw_ranges.get(mesh).copied(),
                });
            }
        }
    }

}

/// Un mesh du modèle prêt à être dessiné.
pub struct MeshInstance {
    pub mesh: MeshHandle,
    /// Matrice monde relative au modèle.
    pub transform: Mat4,
    /// Indice dans `Model::skins` si le mesh est skinné.
    pub skin: Option<usize>,
    /// Sous-plage du mesh utilisée par cette instance, si elle existe.
    pub draw_range: Option<MeshDrawRange>,
}