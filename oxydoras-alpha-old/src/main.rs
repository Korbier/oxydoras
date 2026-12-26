pub mod gamestate;
pub mod renderer;
pub mod error;

use std::path::Path;
use std::path::PathBuf;
use oxydoras_core::common::error::CoreError;
use tracing::{Level};
use tracing_subscriber::{filter, fmt};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use oxydoras_core::application::application::Application;
use crate::gamestate::level_game_state::LevelGameState;
use crate::gamestate::scene_game_state::MainGameState;
use crate::renderer::renderer::Renderer;

type FileType = u32;
const FILETYPE_SCENE: FileType = 0;
const FILETYPE_LEVEL: FileType = 1;

fn main() {
   if let Err(err) = run() {
        eprintln!("{:#?}", err);
    }
}

fn run() -> Result<(), CoreError> {

    let Some(input) = parse_input()? else {
        return Ok(());
    };

    configure_logging();

    Application::new(
        Path::new("oxydoras-alpha/resources/configuration.toml"),
        if input.0 == FILETYPE_SCENE {
            Box::new(MainGameState::new(input.1))
        } else {
            Box::new(LevelGameState::new(input.1))
        },
        Box::new(Renderer::new())
    )?.run()

}

fn parse_input() -> Result<Option<(FileType, PathBuf)>, CoreError> {

    let mut args = std::env::args_os().skip(1);

    let Some(argument) = args.next() else {
        return Ok(Some((FILETYPE_LEVEL, PathBuf::from("resources/level/level_01.toml"))));
    };

    if argument == "--help" || argument == "-h" {
        println!("Usage: oxydoras-alpha [--scene <PATH>]\nDefault scene: scene.toml");
        return Ok(None);
    }

    if argument == "--scene" {

        let scene_path = args.next().ok_or_else(|| {
            CoreError::GenericError("L'option --scene requiert un chemin de fichier.".to_string())
        })?;

        return Ok(Some((FILETYPE_SCENE, PathBuf::from(scene_path))));

    }

    if argument == "--level" {

        let level_path = args.next().ok_or_else(|| {
            CoreError::GenericError("L'option --level requiert un chemin de fichier.".to_string())
        })?;

        return Ok(Some((FILETYPE_LEVEL, PathBuf::from(level_path))));

    }

    if let Some(argument) = args.next() {
        return Err(CoreError::GenericError(format!(
            "Argument inattendu {:?}. Usage: oxydoras-alpha [--scene <PATH>][--level <PATH>]",
            argument
        )));
    }

    Ok(None)

}

fn configure_logging() {

    //let file_appender = tracing_appender::rolling::never("logs", "engine-example-011.log",);
    let (non_blocking, _guard) = tracing_appender::non_blocking(tracing_appender::rolling::never("oxydoras-runtime/logs", "oxydoras-alpha.log",)); //std::io::stdout()
    tracing_subscriber::registry()
        .with(fmt::Layer::default().with_writer(non_blocking))
        .with(filter::Targets::new()
            .with_target("oxydoras_vulkan", Level::TRACE)
            .with_target("oxydoras_core", Level::TRACE)
        )
        .init();

}