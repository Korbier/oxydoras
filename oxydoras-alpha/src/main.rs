//! Un casse-briques, le premier jeu fait avec Oxydoras : `cargo run -p oxydoras-alpha`
//!
//! Pour l'instant, une fenêtre et une scène presque vide. Échap pour quitter.
//!
//! - `breakout.rs` : le jeu, ses entités et ses règles. C'est là que tout se passe ;
//! - `renderer.rs` et `scene_pass.rs` : le rendu. Il dessine tout ce que la scène contient, sans connaître le jeu.
//!
//! Il a besoin de Windows, seul système dont le binding sait créer les surfaces.

mod ecs;
mod breakout;
mod renderer;
mod scene_pass;

use oxydoras_core::application::Application;
use oxydoras_core::rendering::asset::Assets;
use oxydoras_core::application::config::{EngineConfig, RendererConfig, WindowConfig};
use oxydoras_core::error::ErrorReport;

use crate::breakout::Breakout;
use crate::renderer::GameRenderer;

fn main() -> Result<(), ErrorReport> {
    tracing_subscriber::fmt().init();

    let config = EngineConfig {
        window: WindowConfig { title: "Oxydoras : casse-briques".to_string(), width: 1280, height: 720, ..Default::default() },
        renderer: RendererConfig { 
            enable_debugging: false,
            enable_vsync: false, 
            enable_indirect_draw: true,
            ..Default::default() 
        },
    };
    
    // Le jeu remplit `assets`, le `Renderer` vide `updates`.
    let (assets, updates) = Assets::new();
    let (hud_sender, hud_receiver) = std::sync::mpsc::channel();

    Application::new(
        config, 
        Box::new(Breakout::new(assets, hud_sender)), 
        |context| Ok(Box::new(GameRenderer::new(context, updates, hud_receiver)?))
    ).run()?;

    Ok(())
}
