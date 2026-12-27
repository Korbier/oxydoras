use std::error::Error;

use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Window, WindowId};

use crate::renderer::Renderer;

pub fn open() -> Result<(), Box<dyn Error>> {
    let mut application = Application::default();
    EventLoop::new()?.run_app(&mut application)?;

    match application.error {
        Some(error) => Err(error),
        None => Ok(()),
    }
}

#[derive(Default)]
struct Application {
    /// Créée quand Windows est prêt.
    scene: Option<Scene>,
    /// Ce qui a arrêté le programme : winit ne laisse pas ses fonctions renvoyer une erreur.
    error: Option<Box<dyn Error>>,
}

/// Rust détruit les champs dans l'ordre où ils sont écrits : le rendu, puis la fenêtre dont il dépend.
struct Scene {
    renderer: Renderer,
    window: Window,
}

impl Scene {
    fn new(event_loop: &ActiveEventLoop) -> Result<Self, Box<dyn Error>> {
        let attributes = Window::default_attributes().with_title("Oxydoras : triangle avec toolkit").with_inner_size(PhysicalSize::new(800, 600));
        let window = event_loop.create_window(attributes)?;
        let renderer = Renderer::new(&window)?;
        Ok(Self { renderer, window })
    }

    /// Dessine une image, puis demande la suivante. Fenêtre réduite, la boucle s'arrête, et `Resized` la relance.
    fn draw(&mut self) -> Result<(), Box<dyn Error>> {
        let size = self.window.inner_size();
        if size.width > 0 && size.height > 0 {
            self.renderer.draw(size.width, size.height)?;
            self.window.request_redraw();
        }
        Ok(())
    }
}

impl Application {
    /// Garde l'erreur pour `open`, et ferme le programme.
    fn stop(&mut self, event_loop: &ActiveEventLoop, error: Box<dyn Error>) {
        self.error = Some(error);
        event_loop.exit();
    }
}

impl ApplicationHandler for Application {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.scene.is_none() {
            match Scene::new(event_loop) {
                Ok(scene) => self.scene = Some(scene),
                Err(error) => self.stop(event_loop, error),
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some(scene) = &mut self.scene else { return };
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(_) => {
                scene.renderer.window_resized();
                scene.window.request_redraw();
            }
            WindowEvent::RedrawRequested => {
                if let Err(error) = scene.draw() {
                    self.stop(event_loop, error);
                }
            }
            _ => {}
        }
    }
}
