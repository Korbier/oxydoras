//! Un modèle 3D lu dans un fichier glTF : `cargo run --release -p oxydoras-example --example 1022_models`
//!
//! Il montre le robot de `robot.gltf`. Pour un autre modèle, `.gltf` ou `.glb`, donne son chemin :
//! `cargo run --release -p oxydoras-example --example 1022_models -- "C:\modèles\lantern.glb"`. Khronos en propose des dizaines, gratuits, sur
//! <https://github.com/KhronosGroup/glTF-Sample-Assets>.
//!
//! - N pour ajouter un exemplaire, sans relire le fichier ;
//! - Espace pour arrêter la rotation, et la relancer ;
//! - ZQSD ou les flèches pour se déplacer, page précédente et page suivante pour monter et descendre ;
//! - la souris, bouton droit tenu, pour regarder autour de soi ;
//! - Échap pour quitter.
//!
//! Le trajet d'un modèle :
//! 1. `ModelFile::load` lit le fichier et ses images ;
//! 2. `upload` envoie les meshes, les textures et les matériaux au GPU, une seule fois ;
//! 3. `spawn` crée les entités, une par nœud du fichier, autant de fois qu'on veut.
//!
//! Ouvre `robot.gltf` dans un éditeur : c'est du texte. Ses trois meshes lisent les mêmes 24 sommets, ceux d'un cube, et changent seulement de
//! matériau. Déplace un nœud, enregistre et relance.
//!
//! Sans `--release`, un gros modèle met longtemps à arriver. Il a besoin de Windows, seul système dont le binding sait créer les surfaces.

// Le `Renderer` de l'exemple 1024 dessine n'importe quelle `SceneView` éclairée, normal maps et transparence comprises : il convient tel quel.
#[path = "../1024_transparency/renderer.rs"]
mod renderer;
#[path = "../1024_transparency/scene_pass.rs"]
mod scene_pass;
mod showroom;

use oxydoras_core::application::Application;
use oxydoras_core::application::config::{EngineConfig, WindowConfig};
use oxydoras_core::error::ErrorReport;
use oxydoras_core::rendering::asset::Assets;
use oxydoras_example::{FREE_CAMERA, QUIT, print_controls};

use crate::renderer::SceneRenderer;
use crate::showroom::Showroom;

const ROBOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/1022_models/robot.gltf");

fn main() -> Result<(), ErrorReport> {
    tracing_subscriber::fmt().init();
    print_controls(&[&[("N", "ajouter un exemplaire"), ("Espace", "arrêter ou relancer la rotation")], FREE_CAMERA, QUIT]);
    let path = std::env::args().nth(1).unwrap_or_else(|| ROBOT.to_string());

    let config = EngineConfig {
        window: WindowConfig { title: "Oxydoras : modèles glTF".to_string(), width: 1280, height: 720, ..Default::default() },
        ..Default::default()
    };
    // Le jeu remplit `assets`, le `Renderer` vide `updates`.
    let (assets, updates) = Assets::new();
    Application::new(config, Box::new(Showroom::new(&assets, &path)?), |context| Ok(Box::new(SceneRenderer::new(context, updates)?))).run()?;
    Ok(())
}
