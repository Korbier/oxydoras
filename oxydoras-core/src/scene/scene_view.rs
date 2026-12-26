use crate::scene::Cameras;

/// Une photo de la scène : tout ce que le [`Renderer`](crate::render::Renderer) sait du jeu pour dessiner une frame.
///
/// Les états la remplissent dans [`build_view`](crate::game_state::GameState::build_view). Elle ne contient que des valeurs, jamais de
/// lien vers le jeu : le rendu ne dépend pas de la façon dont le jeu range ses objets.
#[derive(Debug, Clone, Default)]
pub struct SceneView {
    /// D'où la scène est vue. Un `Renderer` simple ne dessine que pour [`Cameras::main`].
    pub cameras: Cameras,
}
