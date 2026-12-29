use dear_imgui_rs::Ui;
use crate::input::KeyCode;
use crate::rendering::debug::stats_window::stats_window_on_the_right;
use crate::scene::SceneView;

/// [`stats_window`](crate::rendering::debug::stats_window), que F1 ouvre et ferme, en haut à droite de l'écran.
///
/// À garder dans les panneaux du jeu. Un `Renderer` sans interface peut se servir de [`StatsOverlay`](crate::rendering::debug::StatsOverlay).
///
/// ```
/// use oxydoras_core::rendering::debug::{StatsPanel, Ui};
/// use oxydoras_core::scene::SceneView;
///
/// // À donner à `GuiPass::new`.
/// fn panels() -> impl FnMut(&Ui, &SceneView) {
///     let mut stats = StatsPanel::default();
///     move |ui, view| stats.show(ui, view)
/// }
/// ```
#[derive(Debug, Clone, Default)]
pub struct StatsPanel {
    is_open: bool,
}

impl StatsPanel {
    /// La touche qui ouvre et ferme la fenêtre.
    pub const KEY: KeyCode = KeyCode::F1;

    /// Déjà ouverte au lancement.
    pub fn opened() -> Self {
        Self { is_open: true }
    }

    /// À appeler à chaque frame, même fermée : c'est ici que la touche est lue.
    pub fn show(&mut self, ui: &Ui, view: &SceneView) {
        self.is_open ^= view.frame.input.is_key_pressed(Self::KEY);
        if self.is_open {
            stats_window_on_the_right(ui, &view.frame.stats);
        }
    }
}
