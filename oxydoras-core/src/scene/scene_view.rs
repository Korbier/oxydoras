use glam::{Mat4, Vec3};
use crate::asset::Handle;
use crate::mesh::Mesh;
use crate::scene::Cameras;

/// Une photo de la scène : tout ce que le [`Renderer`](crate::render::Renderer) sait du jeu pour dessiner une frame.
///
/// Les états la remplissent dans [`build_view`](crate::game_state::GameState::build_view). Elle ne contient que des valeurs, jamais de
/// lien vers le jeu : le rendu ne dépend pas de la façon dont le jeu range ses objets.
#[derive(Debug, Clone, Default)]
pub struct SceneView {
    /// D'où la scène est vue. Un `Renderer` simple ne dessine que pour [`Cameras::main`].
    pub cameras: Cameras,

    /// Ce qu'il y a à dessiner, dans un ordre quelconque. Rempli par [`Scene::build_view`](crate::scene::Scene::build_view).
    pub objects: Vec<ObjectView>,
}

/// Un objet à dessiner.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ObjectView {
    /// Du repère du mesh vers le monde.
    pub world_from_object: Mat4,
    pub mesh: Handle<Mesh>,

    /// Rouge, vert, bleu, de 0 à 1.
    pub color: Vec3,
}
