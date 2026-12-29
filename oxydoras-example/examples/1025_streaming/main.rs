//! Un écran de chargement, puis des ressources ajoutées pendant le jeu : `cargo run --release -p oxydoras-example --example 1025_streaming`
//!
//! - N pour ajouter un tableau : il apparaît quand sa texture est arrivée en entier ;
//! - ZQSD ou les flèches pour se déplacer, page précédente et page suivante pour monter et descendre ;
//! - la souris, bouton droit tenu, pour regarder autour de soi ;
//! - F1 pour ouvrir ou fermer la fenêtre des mesures de temps ;
//! - Échap pour quitter.
//!
//! Le GPU reçoit quelques morceaux par frame, sans dépasser `renderer.upload_budget`. Le moteur s'en charge. Le jeu, lui :
//! 1. ajoute ses ressources, et pose tout de suite ses objets dans la scène ;
//! 2. lit `Assets::progress` pour remplir une barre, et savoir quand lancer la partie : voir `loading_screen.rs` ;
//! 3. envoie `Assets::loading_report` aux panneaux, où `loading_window` montre l'état de chaque ressource.
//!
//! Le budget est ici de 1 Mio au lieu de 8, pour que le chargement dure assez longtemps pour être vu. Les textures sont calculées dans le thread
//! du jeu : N peut donc faire sauter une image, surtout sans `--release`. L'exemple `1026_endless_world` les calcule dans un autre.
//!
//! Il a besoin de Windows, seul système dont le binding sait créer les surfaces.

mod gallery;
mod loading_screen;
mod renderer;
mod scene_pass;

use oxydoras_core::application::Application;
use oxydoras_core::application::config::{EngineConfig, RendererConfig, WindowConfig};
use oxydoras_core::error::ErrorReport;
use oxydoras_core::rendering::asset::{Assets, LoadingReport};
use oxydoras_core::rendering::debug::{StatsPanel, Ui, loading_window, value_channel};
use oxydoras_core::scene::SceneView;
use oxydoras_example::{FREE_CAMERA, QUIT, STATS, print_controls};

use crate::loading_screen::LoadingScreen;
use crate::renderer::StreamingRenderer;

fn main() -> Result<(), ErrorReport> {
    tracing_subscriber::fmt().init();
    print_controls(&[&[("N", "ajouter un tableau")], FREE_CAMERA, STATS, QUIT]);

    let config = EngineConfig {
        window: WindowConfig { title: "Oxydoras : streaming".to_string(), width: 1280, height: 720, ..Default::default() },
        renderer: RendererConfig { upload_budget: 1, ..Default::default() },
    };
    // Le jeu remplit `assets`, le `Renderer` vide `updates`.
    let (assets, updates) = Assets::new();
    let (sender, mut loading) = value_channel(LoadingReport::default());
    let mut stats = StatsPanel::default();
    let panels = move |ui: &Ui, view: &SceneView| {
        stats.show(ui, view);
        loading_window(ui, loading.latest());
    };
    Application::new(config, Box::new(LoadingScreen::new(assets, sender)?), |context| Ok(Box::new(StreamingRenderer::new(context, updates, panels)?))).run()?;
    Ok(())
}
