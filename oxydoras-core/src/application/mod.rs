//! La fenêtre et la boucle de jeu, avec ce dont elles ont besoin :
//!
//! - [`config`] : les réglages, lus dans un fichier TOML ;
//! - [`frame_clock`] : l'horloge, qui fait avancer le jeu à la même vitesse partout ;
//! - [`game_state`] : la pile d'états du jeu, comme la partie et le menu pause ;
//! - [`stats`] : les mesures de temps, sur le CPU et sur le GPU.
//!
//! ```no_run
//! use oxydoras_core::application::Application;
//! use oxydoras_core::application::config::EngineConfig;
//! use oxydoras_core::error::{ErrorReport, GameError};
//! use oxydoras_core::application::game_state::GameState;
//! use oxydoras_core::rendering::{RenderFrame, Renderer};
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
//! fn main() -> Result<(), ErrorReport> {
//!     let config = EngineConfig::load_or_create("config.toml")?;
//!     Application::new(config, Box::new(Level), |_context| Ok(Box::new(LevelRenderer))).run()?;
//!     Ok(())
//! }
//! ```
//!
//! L'exemple `1002_triangle_core` d'`oxydoras-example` est un programme complet.

pub mod config;
mod engine;
pub mod frame_clock;
pub mod game_state;
pub mod stats;

use winit::application::ApplicationHandler;
use winit::event::{DeviceEvent, DeviceId, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Window, WindowId};
use crate::application::engine::{Engine, create_window, is_minimized};
use crate::application::config::EngineConfig;
use crate::error::{CoreError, GameError, keep_first};
use crate::application::game_state::GameState;
use crate::rendering::{CreateRenderer, RenderContext, Renderer};
use crate::application::stats::StatService;

/// Un jeu prêt à démarrer.
///
/// winit tient la boucle et appelle le moteur à chaque événement : c'est l'inverse d'un `while` qui demanderait les événements. Une
/// frame commence à chaque `RedrawRequested`, et demande la suivante en finissant.
pub struct Application {
    config: EngineConfig,
    /// Ce que le jeu fournit, jusqu'au démarrage du moteur.
    game: Option<(Box<dyn GameState>, CreateRenderer)>,
    stats: StatService,
    /// La fenêtre, jusqu'à ce que le moteur la prenne.
    window: Option<Window>,
    /// Créé dès que la fenêtre est visible.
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
        Self {
            config,
            game: Some((initial_state, Box::new(create_renderer))),
            stats: StatService::default(),
            window: None,
            engine: None,
            error: None,
        }
    }

    /// Pour un jeu qui ajoute ses propres mesures de temps : il garde une copie du même service. Voir [`stats`].
    pub fn with_stat_service(self, stats: StatService) -> Self {
        Self { stats, ..self }
    }

    /// Ouvre la fenêtre et fait tourner le jeu, jusqu'à ce qu'elle soit fermée ou que la pile d'états soit vide.
    ///
    /// À appeler dans le thread principal, une seule fois par programme : winit l'impose.
    pub fn run(mut self) -> Result<(), CoreError> {
        self.config.validate()?;
        let event_loop = EventLoop::new().map_err(|cause| CoreError::WindowEventLoopError { cause })?;
        let loop_result = event_loop.run_app(&mut self).map_err(|cause| CoreError::WindowEventLoopError { cause });

        // Même après une erreur, chaque état est prévenu.
        let close_result = self.engine.take().map_or(Ok(()), Engine::close);
        keep_first(keep_first(self.error.map_or(Ok(()), Err), loop_result), close_result)
    }

    /// Démarre le moteur, une seule fois. Attend si la fenêtre est réduite, ce que Windows peut faire dès l'ouverture : `Resized` rappellera
    /// cette fonction.
    fn start_when_visible(&mut self, event_loop: &ActiveEventLoop) {
        let Some(window) = self.window.take_if(|window| !is_minimized(window)) else { return };
        let Some((initial_state, create_renderer)) = self.game.take() else { return };
        match Engine::new(window, &self.config, initial_state, create_renderer, self.stats.clone()) {
            Ok(engine) => self.engine = Some(engine),
            Err(error) => self.stop(event_loop, error),
        }
    }

    /// Garde l'erreur pour `run`, et ferme le jeu.
    fn stop(&mut self, event_loop: &ActiveEventLoop, error: CoreError) {
        self.error.get_or_insert(error);
        event_loop.exit();
    }
}

impl ApplicationHandler for Application {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        // winit peut rappeler cette fonction : la fenêtre ne s'ouvre qu'une fois.
        if self.game.is_none() || self.window.is_some() {
            return;
        }
        match create_window(event_loop, &self.config.window) {
            Ok(window) => {
                self.window = Some(window);
                self.start_when_visible(event_loop);
            }
            Err(error) => self.stop(event_loop, error),
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        // Après `exit`, winit peut encore envoyer quelques événements : ne plus dessiner, surtout après une erreur.
        if event_loop.exiting() {
            return;
        }
        let Some(engine) = &mut self.engine else {
            // La fenêtre était réduite à l'ouverture : elle peut encore être agrandie, ou fermée.
            match event {
                WindowEvent::Resized(_) => self.start_when_visible(event_loop),
                WindowEvent::CloseRequested => event_loop.exit(),
                _ => {}
            }
            return;
        };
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
