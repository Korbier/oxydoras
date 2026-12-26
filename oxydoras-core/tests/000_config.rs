//! Exemple : lire les réglages du moteur, et comprendre un fichier refusé.

use std::error::Error;
use std::fs;
use std::path::PathBuf;

use oxydoras_core::config::{EngineConfig, RendererConfig, WindowConfig};
use oxydoras_core::error::CoreError;

/// Un chemin où écrire, propre à chaque test : ils tournent en même temps.
fn temporary_path(name: &str) -> PathBuf {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_file(&path);
    path
}

fn load_text(name: &str, content: &str) -> Result<EngineConfig, CoreError> {
    let path = temporary_path(name);
    fs::write(&path, content).unwrap();
    EngineConfig::load(&path)
}

#[test]
fn reads_only_what_changes() {
    let config = load_text("partial.toml", "[window]\ntitle = \"Mon jeu\"\nwidth = 1920\n").unwrap();

    // Le reste garde sa valeur par défaut, y compris la partie `renderer`, absente du fichier.
    assert_eq!(config.window, WindowConfig { title: "Mon jeu".to_string(), width: 1920, ..WindowConfig::default() });
    assert_eq!(config.renderer, RendererConfig::default());
}

#[test]
fn accepts_an_empty_file() {
    assert_eq!(load_text("empty.toml", "").unwrap(), EngineConfig::default());
}

#[test]
fn accepts_a_file_from_windows() {
    // Le Bloc-notes peut ajouter une marque au début du fichier, et Windows finit ses lignes par \r\n.
    let config = load_text("windows.toml", "\u{feff}[window]\r\nheight = 600\r\n").unwrap();
    assert_eq!(config.window.height, 600);
}

#[test]
fn creates_a_missing_file_once() {
    let path = temporary_path("created.toml");
    assert_eq!(EngineConfig::load_or_create(&path).unwrap(), EngineConfig::default());
    println!("{}", fs::read_to_string(&path).unwrap()); // visible avec --nocapture

    // Le fichier existe maintenant : il est lu, et plus jamais remplacé.
    let mut config = EngineConfig::load(&path).unwrap();
    config.renderer.enable_vsync = true;
    config.save(&path).unwrap();
    assert_eq!(EngineConfig::load_or_create(&path).unwrap(), config);
}

#[test]
fn keeps_an_invalid_file() {
    let path = temporary_path("kept.toml");
    fs::write(&path, "[window").unwrap();

    assert!(matches!(EngineConfig::load_or_create(&path), Err(CoreError::ConfigInvalidToml { .. })));
    assert_eq!(fs::read_to_string(&path).unwrap(), "[window");
}

#[test]
fn reports_a_missing_file() {
    let path = temporary_path("missing.toml");
    let error = EngineConfig::load(&path).unwrap_err();

    assert!(matches!(&error, CoreError::ConfigFileError { cause, .. } if cause.kind() == std::io::ErrorKind::NotFound));
    assert!(error.to_string().contains("missing.toml"));
}

#[test]
fn rejects_a_misspelled_name() {
    let error = load_text("typo.toml", "[renderer]\nenable_vsnc = true\n").unwrap_err();
    assert!(matches!(error, CoreError::ConfigInvalidToml { .. }));

    // La cause donne la ligne, le nom fautif et ceux qui existent.
    let cause = error.source().expect("la cause donnée par toml").to_string();
    println!("{error}\n{cause}"); // visible avec --nocapture
    assert!(cause.contains("line 2") && cause.contains("enable_vsnc") && cause.contains("enable_vsync"));
}

#[test]
fn rejects_unusable_values() {
    for (name, content, expected) in [
        ("width.toml", "[window]\nwidth = 0\n", "window.width"),
        ("height.toml", "[window]\nheight = 0\n", "window.height"),
        ("no_frame.toml", "[renderer]\nframes_in_flight = 0\n", "renderer.frames_in_flight"),
        ("many_frames.toml", "[renderer]\nframes_in_flight = 5\n", "renderer.frames_in_flight"),
    ] {
        let error = load_text(name, content).unwrap_err();
        assert!(matches!(&error, CoreError::ConfigInvalidValue { field, .. } if *field == expected), "{name} : {error}");
    }
}

#[test]
fn does_not_save_unusable_values() {
    let path = temporary_path("unsaved.toml");
    let mut config = EngineConfig::default();
    config.renderer.frames_in_flight = 0;

    assert!(matches!(config.save(&path), Err(CoreError::ConfigInvalidValue { .. })));
    assert!(!path.exists());
}
