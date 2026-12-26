use glam::Mat4;

/// Squelette d'un modèle glTF : les nœuds dont le mouvement déforme un mesh.
///
/// Un nœud portant un mesh référence un skin (`ModelNode::skin`). Pour chaque sommet,
/// `JOINTS_0` désigne des positions dans `joints` (et non des indices de nœuds).
pub struct Skin {
    pub name: Option<String>,
    /// Indices (de `NodeTree::nodes`) des nœuds qui servent de joints, dans l'ordre de `JOINTS_0`.
    pub joints: Vec<usize>,
    /// Pour chaque joint, transforme un sommet de l'espace du mesh vers l'espace local du joint
    /// tel qu'il était dans la pose de liaison (bind pose). Même longueur que `joints`.
    pub inverse_bind_matrices: Vec<Mat4>,
}
