//! Déformer la peau d'un personnage avec un squelette : `cargo run --release -p oxydoras-example --example 1031_skinning`
//!
//! Le personnage est d'un seul tenant : ses coudes et ses genoux se plient sans se casser. Il porte une lampe, tenue par l'os de sa main.
//!
//! - 1 à 9 pour choisir une animation : attendre, marcher, courir, saluer ;
//! - O pour voir les os à travers la peau ;
//! - C pour passer d'un personnage à une foule de 100, et revenir ;
//! - V pour changer de vitesse : normale, puis au ralenti ;
//! - P pour figer les personnages, et les relancer ;
//! - ZQSD ou les flèches pour se déplacer, page précédente et page suivante pour monter et descendre ;
//! - la souris, bouton droit tenu, pour regarder autour de soi ;
//! - F1 pour ouvrir ou fermer la fenêtre des mesures de temps ;
//! - Échap pour quitter.
//!
//! Pour regarder un autre modèle, donner son chemin : `cargo run --release -p oxydoras-example --example 1031_skinning -- Fox.glb`. Le renard de Khronos
//! se télécharge sur <https://github.com/KhronosGroup/glTF-Sample-Assets/tree/main/Models/Fox>.
//!
//! À lire :
//! 1. dans `shaders/scene.vert`, `world_from_vertex` donne la matrice de chaque sommet : la moyenne de celles de ses os ;
//! 2. dans `scene_pass.rs`, trois ajouts à une passe ordinaire : le `Skin` de chaque objet, les os de la frame, et les poids des sommets ;
//! 3. dans `stage.rs`, un os est une entité comme une autre. Un objet s'y accroche avec `ChildOf`.
//!
//! Il a besoin de Windows, seul système dont le binding sait créer les surfaces.

mod renderer;
mod scene_pass;
mod stage;

use oxydoras_core::application::Application;
use oxydoras_core::application::config::{EngineConfig, WindowConfig};
use oxydoras_core::error::ErrorReport;
use oxydoras_core::rendering::asset::Assets;
use oxydoras_example::{Control, FREE_CAMERA, QUIT, STATS, print_controls};

use crate::renderer::SceneRenderer;
use crate::stage::Stage;

const WALKER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/1031_skinning/walker.glb");

const CONTROLS: &[Control] = &[
    ("1 à 9", "choisir une animation"),
    ("O", "voir les os, ou la peau"),
    ("C", "un personnage, ou une foule de 100"),
    ("V", "changer de vitesse"),
    ("P", "figer ou relancer"),
    ("-- <fichier>", "au lancement : regarder un autre modèle glTF"),
];

fn main() -> Result<(), ErrorReport> {
    tracing_subscriber::fmt().init();
    print_controls(&[CONTROLS, FREE_CAMERA, STATS, QUIT]);

    let config = EngineConfig {
        window: WindowConfig { title: "Oxydoras : squelettes".to_string(), width: 1280, height: 720, ..Default::default() },
        ..Default::default()
    };
    // Le jeu remplit `assets`, le `Renderer` vide `updates`.
    let (assets, updates) = Assets::new();
    let path = std::env::args().nth(1).unwrap_or_else(|| WALKER.to_string());
    let stage = Stage::new(&path, assets)?;
    Application::new(config, Box::new(stage), |context| Ok(Box::new(SceneRenderer::new(context, updates)?))).run()?;
    Ok(())
}
