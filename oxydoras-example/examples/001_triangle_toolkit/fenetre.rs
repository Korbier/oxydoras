use std::error::Error;

use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Window, WindowId};

use crate::rendu::Rendu;

pub fn ouvrir() -> Result<(), Box<dyn Error>> {
    let mut application = Application::default();
    EventLoop::new()?.run_app(&mut application)?;

    match application.erreur {
        Some(erreur) => Err(erreur),
        None => Ok(()),
    }
}

#[derive(Default)]
struct Application {
    /// Créée quand Windows est prêt.
    scene: Option<Scene>,
    /// Ce qui a arrêté le programme : winit ne laisse pas ses fonctions renvoyer une erreur.
    erreur: Option<Box<dyn Error>>,
}

/// Rust détruit les champs dans l'ordre où ils sont écrits : le rendu, puis la fenêtre dont il dépend.
struct Scene {
    rendu: Rendu,
    fenetre: Window,
}

impl Scene {
    fn new(boucle: &ActiveEventLoop) -> Result<Self, Box<dyn Error>> {
        let attributs = Window::default_attributes().with_title("Oxydoras : triangle avec toolkit").with_inner_size(PhysicalSize::new(800, 600));
        let fenetre = boucle.create_window(attributs)?;
        let rendu = Rendu::new(&fenetre)?;
        Ok(Self { rendu, fenetre })
    }

    /// Dessine une image, puis demande la suivante. Fenêtre réduite, la boucle s'arrête, et `Resized` la relance.
    fn dessiner(&mut self) -> Result<(), Box<dyn Error>> {
        let taille = self.fenetre.inner_size();
        if taille.width > 0 && taille.height > 0 {
            self.rendu.dessiner(taille.width, taille.height)?;
            self.fenetre.request_redraw();
        }
        Ok(())
    }
}

impl Application {
    /// Garde l'erreur pour `ouvrir`, et ferme le programme.
    fn arreter(&mut self, boucle: &ActiveEventLoop, erreur: Box<dyn Error>) {
        self.erreur = Some(erreur);
        boucle.exit();
    }
}

impl ApplicationHandler for Application {
    fn resumed(&mut self, boucle: &ActiveEventLoop) {
        if self.scene.is_none() {
            match Scene::new(boucle) {
                Ok(scene) => self.scene = Some(scene),
                Err(erreur) => self.arreter(boucle, erreur),
            }
        }
    }

    fn window_event(&mut self, boucle: &ActiveEventLoop, _: WindowId, evenement: WindowEvent) {
        let Some(scene) = &mut self.scene else { return };
        match evenement {
            WindowEvent::CloseRequested => boucle.exit(),
            WindowEvent::Resized(_) => {
                scene.rendu.fenetre_redimensionnee();
                scene.fenetre.request_redraw();
            }
            WindowEvent::RedrawRequested => {
                if let Err(erreur) = scene.dessiner() {
                    self.arreter(boucle, erreur);
                }
            }
            _ => {}
        }
    }
}
