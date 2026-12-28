//! Un morceau joué en direct, que l'on change pendant qu'il tourne : `cargo run -p oxydoras-example --example 1016_music`
//!
//! - dans un éditeur, ouvre `examples/1016_music/song.strudel`, change une ligne et enregistre : la musique suit aussitôt ;
//! - dans la console, écris `+lead`, `-hats` ou `tension=0.8`, puis Entrée : c'est ce que ferait le jeu.
//!
//! Le jeu crée un `Audio`, qui possède la carte son, puis lui demande une `Music`. Il la garde, et lui parle pendant la partie.
//!
//! Le son a besoin de Windows. Ailleurs, l'exemple tourne en silence.

use std::io::stdin;

use oxydoras_example::print_controls;
use oxydoras_core::audio::{Audio, Music};
use oxydoras_core::error::ErrorReport;

/// Le morceau joué quand la ligne de commande n'en donne pas d'autre.
const SONG: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/1016_music/song.strudel");

fn main() -> Result<(), ErrorReport> {
    // Le moteur signale ainsi une faute dans le fichier, un nom inconnu ou l'absence de carte son.
    tracing_subscriber::fmt().init();
    print_controls(&[&[
        ("+lead", "ajouter une piste"),
        ("-hats", "couper une piste"),
        ("tension=0.8", "changer un paramètre"),
        ("volume=0.5", "changer le volume général"),
        ("Entrée", "revoir les pistes et les paramètres"),
        ("q", "quitter"),
        ("-- mon_morceau.strudel", "jouer un autre fichier"),
    ]]);

    let path = std::env::args().nth(1).unwrap_or_else(|| SONG.into());
    let audio = Audio::new();
    let music = audio.play_music(&path)?;

    println!("À modifier pendant l'écoute : {path}\n");
    print_state(&music);
    for line in stdin().lines().map_while(Result::ok) {
        match line.trim() {
            "q" => break,
            "" => {}
            command => obey(&audio, &music, command),
        }
        print_state(&music);
    }
    // Ici, `audio` est détruit : la musique s'éteint en douceur.
    Ok(())
}

/// `+lead`, `-hats` ou `tension=0.8`.
fn obey(audio: &Audio, music: &Music, command: &str) {
    if let Some((name, value)) = command.split_once('=') {
        match value.trim().parse() {
            Ok(volume) if name.trim() == "volume" => audio.set_volume(volume),
            Ok(value) => music.set_param(name.trim(), value),
            Err(_) => println!("`{value}` n'est pas un nombre"),
        }
    } else if let Some(name) = command.strip_prefix('+') {
        music.set_track(name, true);
    } else if let Some(name) = command.strip_prefix('-') {
        music.set_track(name, false);
    } else {
        println!("`{command}` : il faut `+piste`, `-piste` ou `paramètre=valeur`");
    }
}

fn print_state(music: &Music) {
    let tracks: Vec<String> = music.tracks().iter().map(|track| format!("{}{}", if track.audible { '+' } else { '-' }, track.name)).collect();
    let params: Vec<String> = music.params().iter().map(|param| format!("{}={}", param.name(), param.get())).collect();
    println!("{}  {}", tracks.join(" "), params.join(" "));
}
