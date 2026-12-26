//! L'interface de débogage : des panneaux pour observer et régler le jeu pendant qu'il tourne. Ce n'est pas l'interface du jeu.
//!
//! Elle vient de Dear ImGui, par le crate `dear-imgui-rs`, que le jeu nomme [`imgui`]. Rien n'est gardé entre deux frames : le jeu décrit ses
//! panneaux à chaque image, avec ses propres variables.
//!
//! Deux choses à écrire pour l'afficher. Dans le `Renderer`, une [`GuiPass`](crate::render::passes::GuiPass), la dernière du render graph. Dans
//! chaque état du jeu qui a des panneaux, [`GameState::build_gui`](crate::game_state::GameState::build_gui) :
//!
//! ```
//! use oxydoras_core::error::GameError;
//! use oxydoras_core::game_state::GameState;
//! use oxydoras_core::gui::Ui;
//!
//! struct Level {
//!     speed: f32,
//! }
//!
//! impl GameState for Level {
//!     fn build_gui(&mut self, ui: &Ui) -> Result<(), GameError> {
//!         ui.window("Niveau").build(|| {
//!             ui.text(format!("{:.0} images par seconde", ui.io().framerate()));
//!             ui.slider("vitesse", &mut self.speed, 0.0, 10.0);
//!         });
//!         Ok(())
//!     }
//! }
//! ```
//!
//! Le trajet d'une frame :
//!
//! ```text
//! build_gui ──▶ Gui : des triangles ──▶ SceneView::gui ──▶ GuiPass ──▶ la fenêtre
//!                ▲                                            │
//!                └────────── les textures sont prêtes ────────┘
//! ```

mod gui_frame;

pub use gui_frame::GuiFrame;

/// Tout Dear ImGui : les options des fenêtres, les tableaux, les couleurs... Le jeu a ainsi la même version que le moteur.
pub use dear_imgui_rs as imgui;
pub use dear_imgui_rs::Ui;

use std::sync::Arc;
use std::time::Duration;
use dear_imgui_rs::render::DetachedRendererConsumer;
use dear_imgui_rs::{BackendFlags, ConfigFlags, Context};
use crate::error::CoreError;

/// Transforme les panneaux du jeu en triangles.
///
/// [`Application`](crate::application::Application) s'en sert toute seule. Il ne connaît ni la fenêtre ni Vulkan : il se teste donc sans eux.
/// Dear ImGui n'accepte qu'un thread à la fois pour tout le programme.
pub struct Gui {
    // Détruit avant le contexte, dont il dépend.
    consumer: DetachedRendererConsumer,
    context: Context,
}

impl Gui {
    pub fn new() -> Result<Self, CoreError> {
        let mut context = Context::create();
        // Sinon, Dear ImGui écrirait la place des panneaux dans un fichier `imgui.ini`, là où le jeu est lancé.
        context.set_ini_filename(None::<String>).map_err(gui_error)?;

        let io = context.io_mut();
        io.set_config_flags(io.config_flags() | ConfigFlags::DOCKING_ENABLE);
        // Ce que `GuiPass` sait faire : créer des textures en cours de route, et dépasser 65 536 sommets par liste.
        io.set_backend_flags(io.backend_flags() | BackendFlags::RENDERER_HAS_TEXTURES | BackendFlags::RENDERER_HAS_VTX_OFFSET);
        Ok(Self { consumer: context.create_detached_renderer_consumer().map_err(gui_error)?, context })
    }

    /// La taille de l'écran et le temps écoulé depuis la dernière frame. À appeler avant [`build`](Self::build), sauf si une fenêtre s'en charge.
    pub fn set_screen(&mut self, width: f32, height: f32, elapsed: Duration) {
        let io = self.context.io_mut();
        io.set_display_size([width, height]);
        // Dear ImGui refuse une durée nulle.
        io.set_delta_time(elapsed.as_secs_f32().max(f32::EPSILON));
    }

    /// Une frame de l'interface : `build` décrit les panneaux. Le résultat va dans [`SceneView::gui`](crate::scene::SceneView::gui), puis revient
    /// dans [`finish`](Self::finish) une fois dessiné.
    pub fn build(&mut self, build: impl FnOnce(&Ui) -> Result<(), CoreError>) -> Result<Arc<GuiFrame>, CoreError> {
        let frame = self.context.begin_frame();
        frame.with_ui(build)?;
        Ok(Arc::new(GuiFrame::new(frame.render_snapshot(&self.consumer).map_err(gui_error)?)))
    }

    /// Transmet la réponse de la `GuiPass` : les textures que Dear ImGui a demandées sont prêtes. Sans réponse, il les redemandera.
    pub fn finish(&mut self, frame: Arc<GuiFrame>) -> Result<(), CoreError> {
        // Si le `Renderer` a gardé la frame, elle compte comme une frame sans réponse.
        Arc::into_inner(frame).map_or(Ok(()), GuiFrame::commit).map_err(gui_error)
    }

    /// Pour ce que `Gui` ne propose pas : transmettre des entrées, changer le style ou la police.
    pub fn context_mut(&mut self) -> &mut Context {
        &mut self.context
    }
}

pub(crate) fn gui_error(cause: impl std::error::Error + 'static) -> CoreError {
    CoreError::Gui { cause: Box::new(cause) }
}
