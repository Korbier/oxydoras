//! Un morceau joué en direct, que l'on change pendant qu'il tourne : `cargo run -p oxydoras-example --example 3003_live`
//!
//! - dans un éditeur, ouvre `examples/3002_song_file/song.strudel`, change une ligne et enregistre : la musique suit aussitôt ;
//! - dans la console, écris `+lead`, `-hats` ou `tension=0.8`, puis Entrée : c'est ce que ferait le jeu.
//!
//! Tout le travail est dans `Player` : il lit le fichier, le surveille et joue. Le jeu ne fait que l'ouvrir et lui parler.
//!
//! Le son a besoin de Windows. Ailleurs, l'exemple tourne en silence.

use std::error::Error;
use std::io::stdin;
use std::process::ExitCode;

use oxydoras_example::print_controls;
use oxydoras_ext_strudel::Player;

/// Le morceau de l'exemple précédent.
const SONG: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/3002_song_file/song.strudel");

fn main() -> ExitCode {
    // Le module signale ainsi une faute dans le fichier, un nom inconnu ou l'absence de carte son.
    tracing_subscriber::fmt().init();
    print_controls(&[&[
        ("+lead", "ajouter une piste"),
        ("-hats", "couper une piste"),
        ("tension=0.8", "changer un paramètre"),
        ("Entrée", "revoir les pistes et les paramètres"),
        ("q", "quitter"),
        ("-- mon_morceau.strudel", "jouer un autre fichier"),
    ]]);

    let path = std::env::args().nth(1).unwrap_or_else(|| SONG.into());
    let player = match Player::open(&path) {
        Ok(player) => player,
        Err(error) => {
            // La faute elle-même, avec sa ligne, est dans la cause.
            eprintln!("{error} : {}", error.source().map(ToString::to_string).unwrap_or_default());
            return ExitCode::FAILURE;
        }
    };

    println!("À modifier pendant l'écoute : {path}\n");
    print_state(&player);
    for line in stdin().lines().map_while(Result::ok) {
        match line.trim() {
            "q" => break,
            "" => {}
            command => obey(&player, command),
        }
        print_state(&player);
    }
    // Ici, `player` est détruit : la musique s'éteint en douceur.
    ExitCode::SUCCESS
}

/// `+lead`, `-hats` ou `tension=0.8`.
fn obey(player: &Player, command: &str) {
    if let Some((name, value)) = command.split_once('=') {
        match value.trim().parse() {
            Ok(value) => player.set_param(name.trim(), value),
            Err(_) => println!("`{value}` n'est pas un nombre"),
        }
    } else if let Some(name) = command.strip_prefix('+') {
        player.set_track(name, true);
    } else if let Some(name) = command.strip_prefix('-') {
        player.set_track(name, false);
    } else {
        println!("`{command}` : il faut `+piste`, `-piste` ou `paramètre=valeur`");
    }
}

fn print_state(player: &Player) {
    let tracks: Vec<String> = player.tracks().iter().map(|track| format!("{}{}", if track.audible { '+' } else { '-' }, track.name)).collect();
    let params: Vec<String> = player.params().iter().map(|param| format!("{}={}", param.name(), param.get())).collect();
    println!("{}  {}", tracks.join(" "), params.join(" "));
}
