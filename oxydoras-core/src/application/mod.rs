//! La fenêtre et la boucle de jeu.
//!
//! ```no_run
//! use oxydoras_core::application::Application;
//! use oxydoras_core::config::EngineConfig;
//! use oxydoras_core::error::{CoreError, GameError};
//! use oxydoras_core::game_state::GameState;
//! use oxydoras_core::render::{RenderFrame, Renderer};
//!
//! struct Level;
//! impl GameState for Level {}
//!
//! struct LevelRenderer;
//! impl Renderer for LevelRenderer {
//!     fn render(&mut self, frame: &RenderFrame) -> Result<(), GameError> {
//!         Ok(()) // enregistrer les commandes de dessin dans `frame.commands`
//!     }
//! }
//!
//! fn main() -> Result<(), CoreError> {
//!     let config = EngineConfig::load_or_create("config.toml")?;
//!     Application::new(config, Box::new(Level), |_context| Ok(Box::new(LevelRenderer))).run()
//! }
//! ```
//!
//! L'exemple `002_triangle_core` d'`oxydoras-example` est un programme complet.

mod engine;

use winit::application::ApplicationHandler;
use winit::event::{DeviceEvent, DeviceId, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::WindowId;
use crate::application::engine::Engine;
use crate::config::EngineConfig;
use crate::error::{CoreError, GameError};
use crate::game_state::GameState;
use crate::render::{CreateRenderer, RenderContext, Renderer};

/// Un jeu prêt à démarrer.
///
/// winit tient la boucle et appelle le moteur à chaque événement : c'est l'inverse d'un `while` qui demanderait les événements. Une
/// frame commence à chaque `RedrawRequested`, et demande la suivante en finissant.
pub struct Application {
    config: EngineConfig,
    /// Ce que le jeu fournit, jusqu'à l'ouverture de la fenêtre.
    game: Option<(Box<dyn GameState>, CreateRenderer)>,
    /// Créé avec la fenêtre.
    engine: Option<Engine>,
    /// Ce qui a arrêté le jeu : winit ne laisse pas ses fonctions renvoyer une erreur.
    error: Option<CoreError>,
}

impl Application {
    /// `create_renderer` est appelée quand la fenêtre est ouverte et le GPU choisi, juste avant l'arrivée de `initial_state`.
    pub fn new<F>(config: EngineConfig, initial_state: Box<dyn GameState>, create_renderer: F) -> Self
    where
        F: FnOnce(&RenderContext) -> Result<Box<dyn Renderer>, GameError> + 'static,
    {
        Self { config, game: Some((initial_state, Box::new(create_renderer))), engine: None, error: None }
    }

    /// Ouvre la fenêtre et fait tourner le jeu, jusqu'à ce qu'elle soit fermée ou que la pile d'états soit vide.
    ///
    /// À appeler dans le thread principal, une seule fois par programme : winit l'impose.
    pub fn run(mut self) -> Result<(), CoreError> {
        self.config.validate()?;
        let event_loop = EventLoop::new().map_err(|cause| CoreError::WindowEventLoopError { cause })?;
        let loop_result = event_loop.run_app(&mut self).map_err(|cause| CoreError::WindowEventLoopError { cause });

        // Même après une erreur, chaque état est prévenu. La première erreur est la plus utile : les suivantes en découlent souvent.
        let close_result = self.engine.take().map_or(Ok(()), Engine::close);
        self.error.map_or(Ok(()), Err).and(loop_result).and(close_result)
    }

    /// Garde l'erreur pour `run`, et ferme le jeu.
    fn stop(&mut self, event_loop: &ActiveEventLoop, error: CoreError) {
        self.error.get_or_insert(error);
        event_loop.exit();
    }
}

impl ApplicationHandler for Application {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if let Some((initial_state, create_renderer)) = self.game.take() {
            match Engine::new(event_loop, &self.config, initial_state, create_renderer) {
                Ok(engine) => self.engine = Some(engine),
                Err(error) => self.stop(event_loop, error),
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        // Après `exit`, winit peut encore envoyer quelques événements : ne plus dessiner, surtout après une erreur.
        if event_loop.exiting() {
            return;
        }
        let Some(engine) = &mut self.engine else { return };
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(_) => engine.window_resized(),
            WindowEvent::RedrawRequested => match engine.run_frame() {
                Ok(true) => {}
                Ok(false) => event_loop.exit(),
                Err(error) => self.stop(event_loop, error),
            },
            event => engine.input.window_event(&event),
        }
    }

    fn device_event(&mut self, _: &ActiveEventLoop, _: DeviceId, event: DeviceEvent) {
        if let Some(engine) = &mut self.engine {
            engine.input.device_event(&event);
        }
    }
}
