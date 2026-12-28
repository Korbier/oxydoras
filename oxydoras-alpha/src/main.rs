//! Un casse-briques, le premier jeu fait avec Oxydoras : `cargo run -p oxydoras-alpha`
//!
//! Les flèches déplacent la raquette, P met en pause, Entrée relance une partie finie. Échap quitte, ou ferme la pause.
//!
//! - `states/` : les états du jeu. `game.rs` crée la partie, `game_ecs.rs` contient ses composants et ses règles, puis viennent la pause et la
//!   fin de partie ;
//! - `rendering/` : le rendu. Il dessine tout ce que la scène contient, et affiche le score reçu du jeu par un canal ;
//! - `res/music/` : la musique, un fichier Strudel que l'on peut modifier pendant que le jeu tourne.
//!
//! `RUST_LOG=info,gui=debug` affiche dans la console tout ce que le jeu envoie à l'interface.
//!
//! Il a besoin de Windows, seul système dont le binding sait créer les surfaces.

mod states;
mod rendering;

use std::rc::Rc;

use oxydoras_core::application::Application;
use oxydoras_core::audio::Audio;
use oxydoras_core::rendering::asset::Assets;
use oxydoras_core::rendering::debug::value_channel;
use oxydoras_core::application::config::{EngineConfig, RendererConfig, WindowConfig};
use oxydoras_core::error::ErrorReport;
use tracing_subscriber::filter::{LevelFilter, Targets};
use tracing_subscriber::prelude::*;

use crate::states::game::{Game, Hud};
use crate::rendering::renderer::GameRenderer;

/// Affiche les messages du moteur et du jeu dans la console. La variable d'environnement `RUST_LOG` choisit lesquels, `info` par défaut.
fn show_traces() {
    let filter = std::env::var("RUST_LOG").ok().and_then(|filter| filter.parse().ok()).unwrap_or(Targets::new().with_default(LevelFilter::INFO));
    tracing_subscriber::registry().with(tracing_subscriber::fmt::layer()).with(filter).init();
}

fn main() -> Result<(), ErrorReport> {
    show_traces();

    let config = EngineConfig {
        window: WindowConfig { title: "Oxydoras : casse-briques".to_string(), width: 1280, height: 720, ..Default::default() },
        renderer: RendererConfig { enable_debugging: false, enable_vsync: false, enable_indirect_draw: true, ..Default::default() },
    };

    // Le jeu remplit `assets`, le `Renderer` vide `updates`.
    let (assets, updates) = Assets::new();
    let (hud_sender, hud_receiver) = value_channel(Hud::default());

    let audio = Rc::new(Audio::new());

    Application::new(config, Box::new(Game::new(assets, hud_sender, audio)), |context| Ok(Box::new(GameRenderer::new(context, updates, hud_receiver)?))).run()?;

    Ok(())
}
