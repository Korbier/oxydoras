//! Exemple : charger un bruitage, puis le jouer quand quelque chose arrive dans le jeu. Marche aussi sans carte son : le jeu reste alors muet.

use std::fs;
use std::path::PathBuf;

use oxydoras_core::audio::{Audio, Playback, Sound};
use oxydoras_core::error::CoreError;

/// Écrit le fichier, le charge, puis l'efface.
fn load(audio: &Audio, name: &str, text: &str) -> Result<Sound, CoreError> {
    let path: PathBuf = std::env::temp_dir().join(format!("oxydoras-core-{}-{name}.strudel", std::process::id()));
    fs::write(&path, text).unwrap();
    let sound = audio.load_sound(&path);
    _ = fs::remove_file(&path);
    sound
}

/// Chaque brique cassée d'affilée sonne un peu plus haut.
#[test]
fn plays_a_sound_for_each_event() {
    let audio = Audio::new();
    let brick = load(&audio, "brick", r#"note("c5").decay(.09).sustain(0)"#).unwrap();

    audio.play(&brick);
    for broken in 1..100 {
        audio.play_with(&brick, Playback { pitch: 1.0 + broken as f32 * 0.05, volume: 0.8 });
    }
}

/// Le cycle dure deux secondes, mais la note est courte : le silence qui la suit n'est pas gardé.
#[test]
fn keeps_only_what_is_heard() {
    let audio = Audio::new();
    let short = load(&audio, "short", r#"note("c5").decay(.1).sustain(0)"#).unwrap();
    assert!((0.05..0.2).contains(&short.duration()), "{} s", short.duration());
    let silent = load(&audio, "silent", r#"_a: note("c5")"#).unwrap();
    assert_eq!(silent.duration(), 0.0);
    audio.play(&silent);
}

#[test]
fn refuses_a_wrong_sound() {
    let audio = Audio::new();
    assert!(matches!(audio.load_sound("nowhere/nothing.strudel"), Err(CoreError::MusicFileError { .. })));
    assert!(matches!(load(&audio, "wrong", "note("), Err(CoreError::MusicInvalid { .. })));
}
