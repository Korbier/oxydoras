use bevy_ecs::prelude::Component;
use glam::Mat4;

/// Lit un clip d'animation d'un modèle (`ModelComponent` sur la même entité).
#[derive(Component)]
pub struct AnimationPlayerComponent {
    /// Indice du clip dans `Model::animations`.
    pub clip_index: usize,
    /// Position de lecture en secondes.
    pub time: f32,
    pub speed: f32,
    pub looping: bool,
    pub playing: bool,
    /// Matrices monde de chaque nœud du modèle pour la pose courante (indices glTF).
    /// Vide tant que le modèle n'est pas chargé ou que le clip n'existe pas : le modèle est alors dessiné au repos.
    pub node_matrices: Vec<Mat4>,
    /// Matrices du pas fixe précédent, pour l'interpolation visuelle entre deux pas.
    pub previous_node_matrices: Vec<Mat4>,
    /// Noms des clips du modèle, pour l'affichage. Renseigné par `Scene::update_animations` dès que le modèle est chargé.
    pub clip_names: Vec<String>,
}

impl AnimationPlayerComponent {

    pub fn new(clip_index: usize, speed: f32, looping: bool) -> Self {
        AnimationPlayerComponent {
            clip_index,
            time: 0.0,
            speed,
            looping,
            playing: true,
            node_matrices: Vec::new(),
            previous_node_matrices: Vec::new(),
            clip_names: Vec::new(),
        }
    }

    /// Démarre le clip `clip_index` depuis le début. La pose est recalculée au prochain pas fixe.
    pub fn select_clip(&mut self, clip_index: usize) {
        self.clip_index = clip_index;
        self.time = 0.0;
        self.playing = true;
    }

    /// Pose à afficher, entre le pas précédent (`factor` = 0) et le pas courant (`factor` = 1).
    /// Chaque matrice est décomposée (échelle, rotation, translation) pour que la rotation soit interpolée par slerp.
    pub fn interpolated_node_matrices(&self, factor: f32) -> Vec<Mat4> {
        if self.previous_node_matrices.len() != self.node_matrices.len() {
            return self.node_matrices.clone();
        }
        self.previous_node_matrices.iter().zip(&self.node_matrices).map(|(previous, current)| {
            let (previous_scale, previous_rotation, previous_translation) = previous.to_scale_rotation_translation();
            let (current_scale, current_rotation, current_translation) = current.to_scale_rotation_translation();
            Mat4::from_scale_rotation_translation(
                previous_scale.lerp(current_scale, factor),
                previous_rotation.slerp(current_rotation, factor),
                previous_translation.lerp(current_translation, factor),
            )
        }).collect()
    }

}
