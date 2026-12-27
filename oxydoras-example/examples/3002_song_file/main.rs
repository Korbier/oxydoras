//! Un morceau écrit en Strudel, dans `song.strudel`, transformé en fichier WAV : `cargo run -p oxydoras-example --example 3002_song_file`
//!
//! À la fin de la commande, change le morceau comme le ferait le jeu : `-- tension=1 +lead -hats` ouvre le filtre, ajoute la mélodie et coupe
//! le charleston.
//!
//! L'exemple `1016_music` joue le même morceau en direct. Pas besoin de Windows ici.

use std::error::Error;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;
use std::process::ExitCode;

use oxydoras_example::print_controls;
use oxydoras_ext_strudel::{Song, write_wav};

const SONG: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/3002_song_file/song.strudel");
/// `target` est ignoré par git.
const OUTPUT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../target/song.wav");
const SAMPLE_RATE: u32 = 48_000;
const CYCLES: u32 = 16;

fn main() -> ExitCode {
    print_controls(&[&[("-- +lead", "ajouter une piste coupée"), ("-- -hats", "couper une piste"), ("-- tension=1", "changer un paramètre"), ("-- mon_morceau.strudel", "lire un autre fichier")]]);

    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            // La faute elle-même, avec sa ligne, est dans la cause.
            eprintln!("{error}");
            let mut cause = error.source();
            while let Some(error) = cause {
                eprintln!("  {error}");
                cause = error.source();
            }
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let path = arguments.iter().find(|argument| argument.ends_with(".strudel")).map_or(SONG, String::as_str);

    let mut song = Song::load(path)?;
    for argument in arguments.iter().filter(|argument| *argument != path) {
        change(&mut song, argument)?;
    }

    println!("{path}");
    for track in &song.tracks {
        println!("  piste {:8} {}", track.name, if track.muted { "coupée" } else { "jouée" });
    }
    for param in &song.params {
        let (min, max) = param.range();
        println!("  paramètre {} = {}, entre {min} et {max}", param.name(), param.get());
    }

    let mut file = BufWriter::new(File::create(OUTPUT)?);
    write_wav(&mut file, &song.render(CYCLES, SAMPLE_RATE), SAMPLE_RATE)?;
    file.flush()?;
    println!("À écouter dans {}", Path::new(OUTPUT).canonicalize()?.display());
    Ok(())
}

/// `+lead`, `-hats` ou `tension=1`.
fn change(song: &mut Song, argument: &str) -> Result<(), String> {
    if let Some((name, value)) = argument.split_once('=') {
        let param = song.param(name).ok_or_else(|| format!("le morceau n'a pas de paramètre `{name}`"))?;
        param.set(value.parse().map_err(|_| format!("`{value}` n'est pas un nombre"))?);
        return Ok(());
    }

    let (name, muted) = match (argument.strip_prefix('+'), argument.strip_prefix('-')) {
        (Some(name), _) => (name, false),
        (_, Some(name)) => (name, true),
        _ => return Err(format!("`{argument}` : il faut `+piste`, `-piste` ou `paramètre=valeur`")),
    };
    song.track_mut(name).ok_or_else(|| format!("le morceau n'a pas de piste `{name}`"))?.muted = muted;
    Ok(())
}
