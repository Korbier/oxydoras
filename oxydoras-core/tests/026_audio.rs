//! Exemple : jouer un morceau et le faire évoluer pendant la lecture. Marche aussi sans carte son : le morceau reste alors muet.

use std::fs;
use std::path::PathBuf;
use std::thread::sleep;
use std::time::{Duration, Instant};

use oxydoras_core::audio::{Audio, Music};
use oxydoras_core::error::CoreError;

/// Un fichier effacé à la fin du test.
struct SongFile(PathBuf);

impl SongFile {
    fn new(name: &str, text: &str) -> Self {
        let path = std::env::temp_dir().join(format!("oxydoras-core-{}-{name}.strudel", std::process::id()));
        fs::write(&path, text).unwrap();
        Self(path)
    }
}

impl Drop for SongFile {
    fn drop(&mut self) {
        _ = fs::remove_file(&self.0);
    }
}

fn track_names(music: &Music) -> Vec<String> {
    music.tracks().into_iter().map(|track| track.name).collect()
}

fn wait_for_tracks(music: &Music, expected: &[&str]) {
    let begin = Instant::now();
    while track_names(music) != expected {
        assert!(begin.elapsed() < Duration::from_secs(10), "{:?} au lieu de {expected:?}", track_names(music));
        sleep(Duration::from_millis(10));
    }
}

#[test]
fn reloads_the_file() {
    let file = SongFile::new("reload", r#"drums: s("bd*4")"#);
    let audio = Audio::new();
    let music = audio.play_music(&file.0).unwrap();
    assert_eq!(track_names(&music), ["drums"]);
    music.set_track("drums", false);

    // Une faute : l'ancien morceau reste. Un fichier effacé aussi.
    fs::write(&file.0, r#"drums: s("bd*4").vowel("a")"#).unwrap();
    sleep(Duration::from_millis(500));
    assert_eq!(track_names(&music), ["drums"]);
    fs::remove_file(&file.0).unwrap();
    sleep(Duration::from_millis(500));
    assert_eq!(track_names(&music), ["drums"]);

    fs::write(&file.0, "const tension = slider(0.5, 0, 1)\ndrums: s(\"bd*4\")\nbass: note(\"c2\").gain(tension)").unwrap();
    wait_for_tracks(&music, &["drums", "bass"]);
    assert!(!music.tracks()[0].audible);
    music.set_param("tension", 0.75);
    assert_eq!(music.params()[0].get(), 0.75);
}

#[test]
fn refuses_a_wrong_song() {
    let audio = Audio::new();
    assert!(matches!(audio.play_music("nowhere/nothing.strudel"), Err(CoreError::MusicFileError { .. })));
    let file = SongFile::new("wrong", "drums: s(");
    assert!(matches!(audio.play_music(&file.0), Err(CoreError::MusicInvalid { .. })));
}

/// Du menu à la partie : le second morceau commence pendant que le premier s'éteint. L'ordre de destruction n'a pas d'importance.
#[test]
fn changes_the_song() {
    let (menu, game) = (SongFile::new("menu", r#"pad: note("c3")"#), SongFile::new("game", r#"drums: s("bd*4")"#));
    let audio = Audio::new();
    let mut music = audio.play_music(&menu.0).unwrap();
    music.set_volume(0.5);
    assert_eq!(track_names(&music), ["pad"]);

    music = audio.play_music(&game.0).unwrap();
    audio.set_volume(0.2);
    sleep(Duration::from_millis(100));
    assert_eq!(track_names(&music), ["drums"]);
    drop(audio);
    music.set_track("drums", false);
    assert!(!music.tracks()[0].audible);
}
