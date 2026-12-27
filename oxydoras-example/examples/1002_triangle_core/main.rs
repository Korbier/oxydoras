//! Le même triangle, avec `oxydoras-core` : `cargo run -p oxydoras-example --example 1002_triangle_core`
//!
//! Le moteur ouvre la fenêtre, fait tourner la boucle et présente les images. Il reste à écrire :
//! 1. ici, un `GameState` : ce que fait le jeu. Échap le ferme ;
//! 2. dans `renderer.rs`, un `Renderer` : ce qu'il dessine.
//!
//! Il a besoin de Windows, seul système dont le binding sait créer les surfaces.

mod renderer;

use oxydoras_core::application::Application;
use oxydoras_core::application::config::{EngineConfig, WindowConfig};
use oxydoras_core::error::{ErrorReport, GameError};
use oxydoras_core::application::game_state::{FrameContext, GameState, GameStateCommands};
use oxydoras_core::input::KeyCode;
use oxydoras_example::{QUIT, print_controls};

use crate::renderer::TriangleRenderer;

struct Triangle;

impl GameState for Triangle {
    fn input(&mut self, frame: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
        if frame.input.is_key_pressed(KeyCode::Escape) {
            commands.clear(); // plus aucun état : le jeu s'arrête
        }
        Ok(())
    }
}

fn main() -> Result<(), ErrorReport> {
    // Le moteur et les validation layers parlent avec `tracing` : ceci affiche leurs messages dans la console.
    tracing_subscriber::fmt().init();
    print_controls(&[QUIT]);

    // Un jeu lirait plutôt ces réglages dans un fichier, avec `EngineConfig::load_or_create`.
    let config = EngineConfig {
        window: WindowConfig { title: "Oxydoras : triangle avec core".to_string(), width: 800, height: 600, ..Default::default() },
        ..Default::default()
    };
    Application::new(config, Box::new(Triangle), |context| Ok(Box::new(TriangleRenderer::new(context)?))).run()?;
    Ok(())
}
