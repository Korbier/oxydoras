//! Diriger un personnage au clavier : `cargo run --release -p oxydoras-example --example 1032_character`
//!
//! Il attend, marche, court et salue. Entre deux animations, un fondu de 0,2 seconde évite que ses jambes sautent d'une pose à l'autre.
//!
//! - ZQSD ou les flèches pour marcher, avec Maj pour courir ;
//! - E pour saluer, à l'arrêt ;
//! - F pour comparer les fondus : 0,2 seconde, aucun, puis 1 seconde ;
//! - F2 pour ouvrir ou fermer l'inspecteur : un clic sur `spectator`, le personnage qui salue, permet de changer son animation, de la
//!   ralentir ou de la figer. Celle de `hero`, elle, est choisie à chaque pas par `animate` ;
//! - F1 pour ouvrir ou fermer la fenêtre des mesures de temps ;
//! - Échap pour quitter.
//!
//! À lire dans `level.rs` :
//! 1. `animate` choisit l'animation à chaque pas, d'après ce que fait le personnage. `AnimationPlayer::play` est sans effet si elle est déjà jouée ;
//! 2. `walk` déplace la racine à la vitesse de l'animation : les pieds ne glissent pas sur le sol ;
//! 3. `build_view` place la caméra d'après la position affichée du personnage, et non celle du dernier pas : l'image ne tremble pas.
//!
//! Il a besoin de Windows, seul système dont le binding sait créer les surfaces.

mod level;
mod panels;
mod renderer;
mod scene_pass;

use oxydoras_core::application::Application;
use oxydoras_core::application::config::{EngineConfig, WindowConfig};
use oxydoras_core::error::ErrorReport;
use oxydoras_core::rendering::asset::Assets;
use oxydoras_core::rendering::debug::command_channel;
use oxydoras_example::{Control, QUIT, STATS, print_controls};

use crate::level::Level;
use crate::renderer::SceneRenderer;

const CONTROLS: &[Control] =
    &[("ZQSD ou les flèches", "marcher (WASD sur un clavier QWERTY)"), ("Maj, en marchant", "courir"), ("E", "saluer"), ("F", "changer la durée du fondu : 0,2 s, aucun, 1 s"), ("F2", "ouvrir ou fermer l'inspecteur")];

fn main() -> Result<(), ErrorReport> {
    tracing_subscriber::fmt().init();
    print_controls(&[CONTROLS, STATS, QUIT]);

    let config = EngineConfig {
        window: WindowConfig { title: "Oxydoras : un personnage".to_string(), width: 1280, height: 720, ..Default::default() },
        ..Default::default()
    };
    // Le jeu remplit `assets`, le `Renderer` vide `updates`. Les panneaux envoient des commandes, l'état les reçoit.
    let (assets, updates) = Assets::new();
    let (sender, receiver) = command_channel();
    Application::new(config, Box::new(Level::new(&assets, receiver)), |context| Ok(Box::new(SceneRenderer::new(context, updates, sender)?))).run()?;
    Ok(())
}
