//! Un premier jeu, petit mais complet : `cargo run --release -p oxydoras-example --example 1033_first_game`
//!
//! Un cube bleu ramasse des boules dorées. La page `doc/premier-jeu.md` le construit pas à pas, à partir d'un dossier vide.
//!
//! - ZQSD ou les flèches pour se déplacer ;
//! - Entrée pour rejouer, une fois toutes les boules ramassées ;
//! - F1 pour ouvrir ou fermer la fenêtre des mesures de temps ;
//! - Échap pour quitter.
//!
//! À lire dans cet ordre :
//! 1. `game.rs` : le jeu, avec ses composants, ses règles et ses deux états, la partie et la victoire ;
//! 2. `renderer.rs` : l'enchaînement des passes, et le panneau du score ;
//! 3. `scene_pass.rs` et `shaders/` : la passe qui dessine la scène. Elle ne sait rien de ce jeu, et se copie dans un autre.
//!
//! Il a besoin de Windows, seul système dont le binding sait créer les surfaces.

mod game;
mod renderer;
mod scene_pass;

use oxydoras_core::application::Application;
use oxydoras_core::application::config::{EngineConfig, WindowConfig};
use oxydoras_core::error::ErrorReport;
use oxydoras_core::rendering::asset::Assets;
use oxydoras_core::rendering::debug::value_channel;
use oxydoras_example::{Control, QUIT, STATS, print_controls};

use crate::game::{Game, Hud};
use crate::renderer::GameRenderer;

const CONTROLS: &[Control] = &[("ZQSD ou les flèches", "se déplacer (WASD sur un clavier QWERTY)"), ("Entrée", "rejouer, après la victoire")];

fn main() -> Result<(), ErrorReport> {
    tracing_subscriber::fmt().init();
    print_controls(&[CONTROLS, STATS, QUIT]);

    let config = EngineConfig { window: WindowConfig { title: "Mon premier jeu".to_string(), ..Default::default() }, ..Default::default() };
    // Deux liens entre le jeu et le rendu : les ressources à envoyer au GPU, et le score à afficher.
    let (assets, updates) = Assets::new();
    let (hud_sender, hud_reader) = value_channel(Hud::default());
    Application::new(config, Box::new(Game::new(assets, hud_sender)), |context| Ok(Box::new(GameRenderer::new(context, updates, hud_reader)?))).run()?;
    Ok(())
}
