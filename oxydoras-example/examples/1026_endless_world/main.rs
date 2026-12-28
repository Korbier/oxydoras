//! Un monde sans fin, calculé pendant qu'on le survole : `cargo run --release -p oxydoras-example --example 1026_endless_world`
//!
//! - Espace pour sauter 500 mètres plus loin, là où rien n'est encore calculé ;
//! - ZQSD ou les flèches pour se déplacer, page précédente et page suivante pour monter et descendre ;
//! - la souris, bouton droit tenu, pour regarder autour de soi ;
//! - Échap pour quitter.
//!
//! Le monde est coupé en parcelles. Quand la caméra approche d'une parcelle, le jeu, dans `world.rs` :
//! 1. déclare son mesh et sa texture, avec la fonction qui les calcule, et reçoit leurs handles ;
//! 2. pose tout de suite la parcelle dans la scène : le moteur demande ce qui lui manque, le plus proche d'abord ;
//! 3. y pose aussi un robot. Le premier est posé avant même que `robot.gltf` soit lu.
//!
//! Tout le calcul se fait dans le thread de chargement : le jeu ne s'arrête jamais. Chaque parcelle apparaît quand elle est complète, et libère sa mémoire
//! quand la caméra s'éloigne. Le panneau montre les ressources en cours de lecture, puis en route vers le GPU.
//!
//! Il a besoin de Windows, seul système dont le binding sait créer les surfaces.

// Le `Renderer` de l'exemple 1025, avec son panneau de chargement, dessine n'importe quelle `SceneView` éclairée.
#[path = "../1025_streaming/renderer.rs"]
mod renderer;
#[path = "../1024_transparency/scene_pass.rs"]
mod scene_pass;
mod world;

use oxydoras_core::application::Application;
use oxydoras_core::application::config::{EngineConfig, WindowConfig};
use oxydoras_core::error::ErrorReport;
use oxydoras_core::rendering::asset::{Assets, LoadingReport};
use oxydoras_core::rendering::debug::{Ui, loading_window, value_channel};
use oxydoras_core::scene::SceneView;
use oxydoras_example::{FREE_CAMERA, QUIT, print_controls};

use crate::renderer::StreamingRenderer;
use crate::world::EndlessWorld;

fn main() -> Result<(), ErrorReport> {
    tracing_subscriber::fmt().init();
    print_controls(&[&[("Espace", "sauter 500 mètres plus loin")], FREE_CAMERA, QUIT]);

    let config = EngineConfig {
        window: WindowConfig { title: "Oxydoras : monde sans fin".to_string(), width: 1280, height: 720, ..Default::default() },
        ..Default::default()
    };
    // Le jeu remplit `assets`, le `Renderer` vide `updates`.
    let (assets, updates) = Assets::new();
    let (sender, mut loading) = value_channel(LoadingReport::default());
    let panels = move |ui: &Ui, _view: &SceneView| loading_window(ui, loading.latest());
    Application::new(config, Box::new(EndlessWorld::new(assets, sender)), |context| Ok(Box::new(StreamingRenderer::new(context, updates, panels)?))).run()?;
    Ok(())
}
