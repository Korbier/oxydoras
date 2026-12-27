//! Un premier morceau, écrit dans un fichier WAV à écouter : `cargo run -p oxydoras-example --example 3001_first_song`
//!
//! Les notes sont en mini-notation, et les réglages ont le nom des fonctions de Strudel. Change une ligne, relance, et écoute la différence.
//!
//! Il manque encore la lecture d'un vrai fichier Strudel, et le son en direct : ce sont les prochaines étapes. Pas besoin de Windows ici.

use std::error::Error;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

use oxydoras_example::print_controls;
use oxydoras_music::{MiniError, Note, Pattern, Song, Track, mini, write_wav};

const SAMPLE_RATE: u32 = 48_000;
/// Un cycle dure deux secondes.
const CYCLES: u32 = 16;

fn main() -> Result<(), Box<dyn Error>> {
    print_controls(&[&[("-- mon_morceau.wav", "à la fin de la commande : choisir le fichier à écrire")]]);
    // `target` est ignoré par git.
    let path = std::env::args().nth(1).unwrap_or_else(|| concat!(env!("CARGO_MANIFEST_DIR"), "/../target/first_song.wav").into());

    let frames = first_song()?.render(CYCLES, SAMPLE_RATE);

    let mut file = BufWriter::new(File::create(&path)?);
    write_wav(&mut file, &frames, SAMPLE_RATE)?;
    file.flush()?;

    println!("{} secondes de musique dans {}", frames.len() as u32 / SAMPLE_RATE, Path::new(&path).canonicalize()?.display());
    Ok(())
}

/// Les pistes entrent l'une après l'autre : dans `<0!4 1!12>`, le volume est nul pendant quatre cycles, puis vaut 1 pendant douze.
fn first_song() -> Result<Song, MiniError> {
    Ok(Song::new(vec![
        // Un coup par temps : c'est ce qui fait taper du pied.
        track("kick", &[("s", "bd*4"), ("gain", "<1!15 0>")])?,
        // Le contretemps, entre deux coups de grosse caisse.
        track("hats", &[("s", "[hh [oh hh]]*4"), ("gain", "<0!2 .6!14>"), ("pan", ".6")])?,
        track("clap", &[("s", "~ cp ~ cp"), ("gain", "<0!4 .8!12>")])?,
        // Le filtre s'ouvre pendant quatre cycles, puis se referme d'un coup. Dans le jeu, un paramètre fera ce travail.
        track("bass", &[("note", "<c2 c2 eb2 f2>*8"), ("s", "sawtooth"), ("lpf", "<200 400 800 1600>"), ("lpq", "8"), ("decay", ".15"), ("sustain", ".3"), ("gain", "<0!2 1.1!14>")])?,
        // Un accord par cycle : la virgule joue les trois notes ensemble.
        track("chords", &[("note", "<[c4,eb4,g4] [c4,eb4,g4] [bb3,eb4,g4] [c4,f4,ab4]>"), ("s", "triangle"), ("attack", ".4"), ("release", ".5"), ("gain", "<0!6 .5!10>"), ("pan", ".4")])?,
        track("lead", &[("note", "c5(<3 5>,8) [eb5 g5] <bb4 c6>"), ("s", "square"), ("decay", ".12"), ("sustain", "0"), ("lpf", "2500"), ("gain", "<0!8 .5!8>"), ("pan", "[.2 .8]*4")])?,
    ]))
}

/// La première ligne donne le rythme, les suivantes règlent ses notes. En Strudel, ce serait `kick: s("bd*4").gain("...")`.
fn track(name: &str, lines: &[(&str, &str)]) -> Result<Track, MiniError> {
    let mut notes: Option<Pattern<Note>> = None;
    for (control, text) in lines {
        let control = control.parse().expect("un réglage qui existe");
        let values = mini::parse(text)?;
        notes = Some(match notes {
            Some(notes) => notes.with(control, values),
            None => Pattern::notes(control, values),
        });
    }
    Ok(Track::new(name, notes.unwrap_or_else(Pattern::silence)))
}
