//! Des bruitages, joués au moment où on les demande : `cargo run -p oxydoras-example --example 1018_sounds`
//!
//! - `brick` joue une brique cassée. Une ligne vide rejoue le dernier son, donc plusieurs Entrée rapides les superposent ;
//! - `combo` casse huit briques, chacune un peu plus aiguë : le même son, lu de plus en plus vite ;
//! - dans un éditeur, change `examples/1018_sounds/brick.strudel` et enregistre : l'exemple recharge le fichier avant de le jouer. Un jeu, lui,
//!   charge ses sons une fois, au démarrage.
//!
//! Le son a besoin de Windows. Ailleurs, l'exemple tourne en silence.

use std::io::stdin;
use std::thread::sleep;
use std::time::Duration;

use oxydoras_example::print_controls;
use oxydoras_core::audio::{Audio, Playback, Sound};
use oxydoras_core::error::{CoreError, ErrorReport};

const FOLDER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/1018_sounds");
const NAMES: [&str; 5] = ["paddle", "wall", "brick", "lost", "win"];

/// La gamme mineure, en demi-tons au-dessus de la première note.
const SCALE: [f32; 8] = [0.0, 2.0, 3.0, 5.0, 7.0, 8.0, 10.0, 12.0];

fn main() -> Result<(), ErrorReport> {
    // Le moteur signale ainsi l'absence de carte son.
    tracing_subscriber::fmt().init();
    print_controls(&[&[
        ("paddle, wall, brick, lost, win", "jouer un son"),
        ("combo", "huit briques, de plus en plus aiguës"),
        ("pitch=1.5", "changer la hauteur des sons suivants"),
        ("volume=0.5", "changer leur volume"),
        ("Entrée", "rejouer le dernier son"),
        ("q", "quitter"),
    ]]);

    let audio = Audio::new();
    // Une faute dans un fichier se voit dès le démarrage.
    for name in NAMES {
        println!("{name:8} {:.2} s", load(&audio, name)?.duration());
    }

    let mut last = "brick".to_string();
    let mut playback = Playback::default();
    for line in stdin().lines().map_while(Result::ok) {
        let command = line.trim();
        if command == "q" {
            break;
        }
        if let Some((name, value)) = command.split_once('=') {
            match (name.trim(), value.trim().parse()) {
                ("pitch", Ok(pitch)) => playback.pitch = pitch,
                ("volume", Ok(volume)) => playback.volume = volume,
                _ => println!("`{command}` : il faut `pitch=nombre` ou `volume=nombre`"),
            }
            continue;
        }
        if command == "combo" || NAMES.contains(&command) {
            last = command.to_string();
        } else if !command.is_empty() {
            println!("`{command}` : son inconnu");
            continue;
        }
        if let Err(error) = play(&audio, &last, playback) {
            println!("{}", ErrorReport::from(error));
        }
    }
    Ok(())
}

fn load(audio: &Audio, name: &str) -> Result<Sound, CoreError> {
    audio.load_sound(format!("{FOLDER}/{name}.strudel"))
}

fn play(audio: &Audio, name: &str, playback: Playback) -> Result<(), CoreError> {
    if name != "combo" {
        audio.play_with(&load(audio, name)?, playback);
        return Ok(());
    }
    let brick = load(audio, "brick")?;
    for semitones in SCALE {
        // Douze demi-tons font une octave, donc une hauteur doublée.
        audio.play_with(&brick, Playback { pitch: playback.pitch * 2.0_f32.powf(semitones / 12.0), ..playback });
        sleep(Duration::from_millis(150));
    }
    Ok(())
}
