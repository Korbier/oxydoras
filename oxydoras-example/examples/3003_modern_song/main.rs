//! Un morceau électro avec tous les effets, qui monte peu à peu comme dans un jeu : `cargo run -p oxydoras-example --example 3003_modern_song`
//!
//! Le fichier `song.strudel` décrit une boucle. Ici, on joue le rôle du jeu : les pistes entrent une par une, et le paramètre `energy` ouvre les
//! filtres. Le résultat est écrit dans un fichier WAV.
//!
//! Pour écouter la boucle et la modifier en direct, sous Windows, donne le même fichier à l'exemple `1016_music` :
//! `cargo run -p oxydoras-example --example 1016_music -- oxydoras-example/examples/3003_modern_song/song.strudel`

use std::error::Error;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

use oxydoras_example::print_controls;
use oxydoras_ext_strudel::live::Sequencer;
use oxydoras_ext_strudel::synth::Frame;
use oxydoras_ext_strudel::{Song, write_wav};

const SONG: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/3003_modern_song/song.strudel");
/// `target` est ignoré par git.
const OUTPUT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../target/modern-song.wav");
const SAMPLE_RATE: u32 = 48_000;

/// Ce que fait le jeu, partie par partie : le nombre de cycles, l'énergie à la fin, et les pistes qui s'entendent.
const SCENARIO: &[(f32, f32, &[&str])] = &[
    (4.0, 0.35, &["pads"]),
    (4.0, 0.5, &["pads", "kick", "hats"]),
    (4.0, 0.3, &["kick", "hats", "clap", "bass", "sub"]),
    (4.0, 0.7, &["kick", "hats", "clap", "bass", "sub", "pluck"]),
    (2.0, 1.0, &["pads", "pluck"]),
    (8.0, 0.9, &["kick", "hats", "clap", "bass", "sub", "pads", "pluck"]),
    (2.0, 0.0, &["pads"]),
    // Le temps que la réverbération s'éteigne.
    (2.0, 0.0, &[]),
];

fn main() -> Result<(), Box<dyn Error>> {
    print_controls(&[&[("Aucune", "le morceau est écrit dans un fichier WAV")]]);

    let song = Song::load(SONG)?;
    let frames_per_cycle = SAMPLE_RATE as f32 / song.cycles_per_second.to_f64() as f32;

    // Ce que fait `oxydoras_core::audio`, sans thread ni carte son.
    let mut sequencer = Sequencer::new(song);
    let mut engine = sequencer.connect(SAMPLE_RATE);
    let controls = sequencer.controls().clone();

    let mut frames = Vec::new();
    let mut energy = 0.1;
    for (cycles, next_energy, tracks) in SCENARIO {
        println!("{:3} s : {}", frames.len() / SAMPLE_RATE as usize, tracks.join(", "));
        for track in controls.tracks() {
            controls.set_track(&track.name, tracks.contains(&track.name.as_str()));
        }

        // Une « image » du jeu dure un centième de seconde.
        let mut part = vec![Frame::default(); (cycles * frames_per_cycle) as usize];
        let length = part.len() as f32;
        for (index, block) in part.chunks_mut(SAMPLE_RATE as usize / 100).enumerate() {
            let progress = (index * SAMPLE_RATE as usize / 100) as f32 / length;
            controls.set_param("energy", energy + (next_energy - energy) * progress);
            sequencer.advance();
            engine.fill(block);
        }
        frames.extend(part);
        energy = *next_energy;
    }

    let mut file = BufWriter::new(File::create(OUTPUT)?);
    write_wav(&mut file, &frames, SAMPLE_RATE)?;
    file.flush()?;
    println!("À écouter dans {}", Path::new(OUTPUT).canonicalize()?.display());
    Ok(())
}
