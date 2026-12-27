//! Des rythmes écrits en mini-notation, affichés dans la console : `cargo run -p oxydoras-example --example 3000_patterns`
//!
//! Donne ton propre motif pour voir ce qu'il joue : `cargo run -p oxydoras-example --example 3000_patterns -- "bd(3,8), hh*8"`
//!
//! Il n'y a pas encore de son : chaque ligne montre un cycle, soit deux secondes par défaut, de gauche à droite.
//!
//! C'est le seul exemple qui marche aussi sous Linux : il n'ouvre pas de fenêtre.

use std::collections::BTreeMap;
use std::process::ExitCode;

use oxydoras_example::print_controls;
use oxydoras_ext_strudel::{Atom, Event, Fraction, SyntaxError, Pattern, Span, mini};

/// Combien de cycles afficher.
const CYCLES: i64 = 4;
/// La largeur d'un cycle, en caractères. 48 se divise par 3 comme par 16 : la plupart des rythmes tombent juste.
const WIDTH: i64 = 48;

/// `bd` est la grosse caisse (*bass drum*), `sd` la caisse claire (*snare drum*), et `hh` le charleston (*hi-hat*), une petite cymbale.
const EXAMPLES: &[(&str, &str)] = &[
    ("Un cycle partagé en quatre parts égales", "bd hh sd hh"),
    ("Le rythme de base de la techno", "bd*4, ~ sd ~ sd, hh*8"),
    ("Des crochets : deux coups dans une seule part", "bd [bd bd] sd bd"),
    ("Des chevrons : un seul par cycle, à tour de rôle", "bd <sd cp hh>"),
    ("Un rythme euclidien : trois coups répartis sur huit parts", "bd(3,8), hh*8"),
    ("Du hasard : une note sur deux environ, toujours les mêmes d'un lancement à l'autre", "hh?*16"),
];

fn main() -> ExitCode {
    let custom: Vec<String> = std::env::args().skip(1).collect();
    print_controls(&[&[("-- \"bd(3,8), hh*8\"", "à la fin de la commande : afficher ton propre motif")]]);

    if custom.is_empty() {
        for (title, text) in EXAMPLES {
            println!("{title}");
            show(text).expect("les motifs de l'exemple sont corrects");
        }
        return ExitCode::SUCCESS;
    }

    // Sans guillemets, la console coupe le motif aux espaces.
    match show(&custom.join(" ")) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn show(text: &str) -> Result<(), SyntaxError> {
    let pattern = mini::parse(text)?;
    println!("\"{text}\"\n");
    for cycle in 0..CYCLES {
        println!("  cycle {cycle}");
        print_cycle(&pattern, cycle);
    }
    println!();
    Ok(())
}

/// Une ligne par son, avec un `x` au départ de chaque note.
fn print_cycle(pattern: &Pattern<Atom>, cycle: i64) {
    let mut lines: BTreeMap<String, Vec<char>> = BTreeMap::new();
    for event in pattern.query(Span::cycle(cycle)).iter().filter(|event| Event::has_onset(event)) {
        let column = (event.whole.begin - cycle.into()) * Fraction::from(WIDTH);
        let line = lines.entry(event.value.to_string()).or_insert_with(|| vec!['.'; WIDTH as usize]);
        line[column.floor() as usize] = 'x';
    }
    for (name, line) in lines {
        println!("    {name:>6} |{}|", line.into_iter().collect::<String>());
    }
}
