//! Jouer les animations d'un modèle glTF : `cargo run --release -p oxydoras-example --example 1030_animations`
//!
//! Des robots marchent en rond. Le mouvement des jambes et des bras vient de `robot.gltf` ; le déplacement sur le cercle vient du jeu.
//!
//! - 1 pour marcher, 2 pour attendre, 3 pour saluer, 4 pour sauter une fois ;
//! - T pour que les têtes suivent la caméra, ou reviennent à l'animation ;
//! - V pour changer de vitesse : normale, double, puis au ralenti ;
//! - P pour figer les robots, et les relancer ;
//! - ZQSD ou les flèches pour se déplacer, page précédente et page suivante pour monter et descendre ;
//! - la souris, bouton droit tenu, pour regarder autour de soi ;
//! - F1 pour ouvrir ou fermer la fenêtre des mesures de temps ;
//! - Échap pour quitter.
//!
//! À lire dans `parade.rs` :
//! 1. `AnimationPlayer`, posé sur la racine de chaque robot, joue une animation choisie par son nom ;
//! 2. chaque robot commence à un instant différent, avec `seek`, sinon ils marcheraient tous au pas ;
//! 3. `turn_heads` corrige un nœud après l'animation : les systèmes du jeu ont le dernier mot.
//!
//! Dans `robot.gltf`, qui est du texte, une animation relie des nœuds (`channels`) à des clés (`samplers`). L'interpolation dit comment aller d'une clé
//! à la suivante : `LINEAR` pour les jambes, `CUBICSPLINE` pour les gestes doux, `STEP` pour les yeux, qui clignent d'un coup.
//!
//! Il a besoin de Windows, seul système dont le binding sait créer les surfaces.

mod parade;
mod renderer;
mod scene_pass;

use oxydoras_core::application::Application;
use oxydoras_core::application::config::{EngineConfig, WindowConfig};
use oxydoras_core::error::ErrorReport;
use oxydoras_core::rendering::asset::Assets;
use oxydoras_example::{Control, FREE_CAMERA, QUIT, STATS, print_controls};

use crate::parade::Parade;
use crate::renderer::SceneRenderer;

const CONTROLS: &[Control] = &[("1, 2, 3, 4", "marcher, attendre, saluer, sauter"), ("T", "tourner les têtes vers la caméra, ou les rendre à l'animation"), ("V", "changer de vitesse"), ("P", "figer ou relancer les robots")];

fn main() -> Result<(), ErrorReport> {
    tracing_subscriber::fmt().init();
    print_controls(&[CONTROLS, FREE_CAMERA, STATS, QUIT]);

    let config = EngineConfig {
        window: WindowConfig { title: "Oxydoras : animations".to_string(), width: 1280, height: 720, ..Default::default() },
        ..Default::default()
    };
    // Le jeu remplit `assets`, le `Renderer` vide `updates`.
    let (assets, updates) = Assets::new();
    Application::new(config, Box::new(Parade::new(&assets)), |context| Ok(Box::new(SceneRenderer::new(context, updates)?))).run()?;
    Ok(())
}
