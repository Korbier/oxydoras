//! Exemple : jouer un fichier et le modifier pendant la lecture. Marche aussi sans carte son : le morceau reste alors muet.

use std::fs;
use std::path::PathBuf;
use std::thread::sleep;
use std::time::{Duration, Instant};

use oxydoras_ext_strudel::{LoadError, Player};

/// Un fichier effacé à la fin du test.
struct SongFile(PathBuf);

impl SongFile {
    fn new(name: &str, text: &str) -> Self {
        let path = std::env::temp_dir().join(format!("oxydoras-ext-strudel-{}-{name}.strudel", std::process::id()));
        fs::write(&path, text).unwrap();
        Self(path)
    }
}

impl Drop for SongFile {
    fn drop(&mut self) {
        _ = fs::remove_file(&self.0);
    }
}

fn track_names(player: &Player) -> Vec<String> {
    player.tracks().into_iter().map(|track| track.name).collect()
}

fn wait_for_tracks(player: &Player, expected: &[&str]) {
    let begin = Instant::now();
    while track_names(player) != expected {
        assert!(begin.elapsed() < Duration::from_secs(10), "{:?} au lieu de {expected:?}", track_names(player));
        sleep(Duration::from_millis(10));
    }
}

#[test]
fn reloads_the_file() {
    let file = SongFile::new("reload", r#"drums: s("bd*4")"#);
    let player = Player::open(&file.0).unwrap();
    assert_eq!(track_names(&player), ["drums"]);
    player.set_track("drums", false);

    // Une faute : l'ancien morceau reste. Un fichier effacé aussi.
    fs::write(&file.0, r#"drums: s("bd*4").vowel("a")"#).unwrap();
    sleep(Duration::from_millis(500));
    assert_eq!(track_names(&player), ["drums"]);
    fs::remove_file(&file.0).unwrap();
    sleep(Duration::from_millis(500));
    assert_eq!(track_names(&player), ["drums"]);

    fs::write(&file.0, "const tension = slider(0.5, 0, 1)\ndrums: s(\"bd*4\")\nbass: note(\"c2\").gain(tension)").unwrap();
    wait_for_tracks(&player, &["drums", "bass"]);
    assert!(!player.tracks()[0].audible);
    player.set_param("tension", 0.75);
    assert_eq!(player.params()[0].get(), 0.75);
}

#[test]
fn refuses_a_wrong_song() {
    assert!(matches!(Player::open("nowhere/nothing.strudel"), Err(LoadError::File { .. })));
    let file = SongFile::new("wrong", "drums: s(");
    assert!(matches!(Player::open(&file.0), Err(LoadError::Syntax { .. })));
}
