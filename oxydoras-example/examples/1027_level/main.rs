//! Un niveau chargé pièce par pièce : `cargo run --release -p oxydoras-example --example 1027_level`
//!
//! Avance tout droit : trois pièces en enfilade, puis un jardin.
//!
//! - 1, 2, 3 et 4 pour aller directement dans le hall, la galerie, l'atelier ou le jardin ;
//! - C, dans le jardin, pour faire venir le colosse avant tout le reste ;
//! - R pour tout enlever et recommencer ;
//! - ZQSD ou les flèches pour se déplacer, page précédente et page suivante pour monter et descendre ;
//! - la souris, bouton droit tenu, pour regarder autour de soi ;
//! - Échap pour quitter.
//!
//! Le niveau entier est posé dans la scène dès le début, mais rien n'est lu. Chaque partie arrive d'une façon différente :
//!
//! | Partie | Qui demande | Priorité |
//! | --- | --- | --- |
//! | Le hall | l'écran de chargement, avec `Scene::request` | `Urgent` |
//! | La pièce suivante | le jeu, dès qu'on entre dans une pièce | `Background`, puis `Urgent` devant la porte si elle n'est pas prête |
//! | Le sol du jardin | le jeu, depuis l'atelier | `Background`, puis `Urgent` |
//! | Les menhirs du jardin | le dessin, quand la porte s'ouvre | selon la distance : `High`, `Normal` ou `Low` |
//! | Le colosse, au fond du jardin | le dessin, ou le jeu avec C | `Low`, ou `Urgent` |
//!
//! Le panneau « Niveau » montre où en est chaque pièce. Le panneau « Chargement » montre la file, la ressource la plus pressée en haut. Tout est dans
//! `level.rs` ; `loading_screen.rs` n'attend que le hall.
//!
//! Le GPU ne reçoit ici que 2 Mio par frame au lieu de 8, pour laisser le temps de regarder. Il a besoin de Windows, seul système dont le binding sait
//! créer les surfaces.

mod images;
mod level;
mod loading_screen;
mod panels;
// La passe de l'exemple 1024 et le `Renderer` de l'exemple 1025 dessinent n'importe quelle `SceneView` éclairée.
#[path = "../1025_streaming/renderer.rs"]
mod renderer;
#[path = "../1024_transparency/scene_pass.rs"]
mod scene_pass;

use oxydoras_core::application::Application;
use oxydoras_core::application::config::{EngineConfig, RendererConfig, WindowConfig};
use oxydoras_core::error::ErrorReport;
use oxydoras_core::rendering::asset::Assets;
use oxydoras_core::rendering::debug::value_channel;
use oxydoras_example::{FREE_CAMERA, QUIT, print_controls};

use crate::loading_screen::LoadingScreen;
use crate::panels::{LevelReport, level_panels};
use crate::renderer::StreamingRenderer;

fn main() -> Result<(), ErrorReport> {
    tracing_subscriber::fmt().init();
    print_controls(&[&[("1, 2, 3, 4", "aller dans le hall, la galerie, l'atelier, le jardin"), ("C", "faire venir le colosse du jardin en urgence"), ("R", "tout enlever et recommencer")], FREE_CAMERA, QUIT]);

    let config = EngineConfig {
        window: WindowConfig { title: "Oxydoras : un niveau".to_string(), width: 1280, height: 720, ..Default::default() },
        renderer: RendererConfig { upload_budget: 2, ..Default::default() },
    };
    // Le jeu remplit `assets`, le `Renderer` vide `updates`.
    let (assets, updates) = Assets::new();
    let (sender, reports) = value_channel(LevelReport::default());
    Application::new(config, Box::new(LoadingScreen::new(assets, sender)), |context| Ok(Box::new(StreamingRenderer::new(context, updates, level_panels(reports))?))).run()?;
    Ok(())
}
