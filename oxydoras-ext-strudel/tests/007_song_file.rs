//! Exemple : lire un morceau écrit en Strudel, couper ses pistes, changer ses paramètres, et comprendre une faute.

use std::error::Error;

use oxydoras_ext_strudel::{Event, Fraction, LoadError, Note, Song, Span};

const SONG: &str = r#"
setcpm(120/4) // 120 temps par minute

const tension = slider(0.25, 0, 1)

drums: s("bd*4")
_bass: note("c2 eb2")
  .s("sawtooth")
  .lpf(tension.range(200, 1000))
"#;

/// Les notes d'une piste qui partent pendant un cycle.
fn notes(song: &mut Song, track: &str, cycle: i64) -> Vec<Note> {
    let track = song.track_mut(track).expect("une piste de ce nom");
    track.notes.query(Span::cycle(cycle)).into_iter().filter(Event::has_onset).map(|event| event.value).collect()
}

fn error(text: &str) -> String {
    text.parse::<Song>().expect_err(text).to_string()
}

#[test]
fn reads_a_song() {
    let mut song: Song = SONG.parse().unwrap();
    assert_eq!(song.cycles_per_second, Fraction::new(1, 2));
    assert_eq!(song.tracks.iter().map(|track| (track.name.as_str(), track.muted)).collect::<Vec<_>>(), [("drums", false), ("bass", true)]);
    assert_eq!(notes(&mut song, "drums", 0).len(), 4);
}

/// Comme un uniform : la valeur change, sans relire le morceau.
#[test]
fn changes_a_parameter() {
    let mut song: Song = SONG.parse().unwrap();
    assert_eq!(notes(&mut song, "bass", 0)[0].low_pass, Some(400.0));

    // Une copie agit sur le même morceau : le jeu peut la garder de son côté.
    let tension = song.param("tension").unwrap().clone();
    tension.set(0.5);
    assert_eq!(notes(&mut song, "bass", 1)[0].low_pass, Some(600.0));

    // Trop grand : ramené à la limite du `slider`.
    tension.set(50.0);
    assert_eq!((tension.get(), tension.range()), (1.0, (0.0, 1.0)));
    tension.set(f32::NAN);
    assert_eq!(tension.get(), 1.0);
    assert!(song.param("unknown").is_none());
}

#[test]
fn mutes_a_track() {
    let mut song: Song = SONG.parse().unwrap();
    let render = |song: &Song| song.render(1, 8000);
    let without_bass = render(&song);
    song.track_mut("bass").unwrap().muted = false;
    assert!(render(&song) != without_bass);

    song.tracks.iter_mut().for_each(|track| track.muted = true);
    assert!(render(&song).iter().all(|frame| frame.left == 0.0));
}

#[test]
fn accepts_different_layouts() {
    let count = |text: &str| text.parse::<Song>().unwrap_or_else(|error| panic!("{text} : {error}")).tracks.len();
    assert_eq!(count(""), 0);
    assert_eq!(count("// rien\n/* rien\nnon plus */"), 0);
    assert_eq!(count("s('bd')"), 1);
    assert_eq!(count("a: s(\"bd\"); b: s(\"sd\")"), 2);
    // Plusieurs pistes sans nom vivent ensemble, mais un nom ne sert qu'une fois.
    assert_eq!(count("$: s(\"bd\")\n$: s(\"sd\")\n_$: s(\"hh\")"), 3);
    // La vitesse peut dépendre d'un paramètre.
    assert_eq!(count("const speed = slider(1, 1, 4)\ns(\"hh*16, bd*4\").fast(speed)"), 1);
    assert_eq!(count("a: s(\"bd\")\n_a: s(\"sd\")"), 1);
}

#[test]
fn explains_a_mistake() {
    assert_eq!(error("bass: note(\"c2\")\n  .vowel(.5)"), "ligne 2, colonne 4 : `vowel` n'existe pas, ou n'est pas encore pris en charge");
    // Dans la mini-notation aussi, la place est celle du fichier.
    assert_eq!(error("bass: note(\"c2 [e2\")"), "ligne 1, colonne 16 : ce groupe n'est pas fermé, il manque `]`");
    assert_eq!(error("bass: note(`c2\n  e2 ]`)"), "ligne 2, colonne 6 : `]` ne ferme aucun groupe ouvert");
    assert_eq!(error("a: s(\"bd piano\")"), "ligne 1, colonne 6 : `piano` n'est pas un son connu");
    assert_eq!(error("a: note(\"c2 h2\")"), "ligne 1, colonne 9 : `h2` n'est pas une note");
    assert_eq!(error("a: s(\"bd\").gain(\"loud\")"), "ligne 1, colonne 17 : il faut un nombre, et non `loud`");
    assert_eq!(error("a: s(\"bd\", \"sd\")"), "ligne 1, colonne 4 : `s` attend une seule valeur, et en reçoit 2");
    assert_eq!(error("a: s(\"bd\""), "ligne 1, colonne 10 : il faut `,` ou `)`, et non la fin du fichier");
    assert_eq!(error("a: s(\"bd)"), "ligne 1, colonne 6 : ce texte n'est pas fermé, il manque \" à la fin");
    assert_eq!(error("a: \"bd\""), "ligne 1, colonne 4 : une piste a besoin de notes, et non un motif : utilise `note(...)` ou `s(...)`");
    assert_eq!(error("s(\"bd\")\ns(\"sd\")"), "ligne 2, colonne 1 : avec plusieurs pistes, chacune a besoin d'un nom : `bass: ...`, ou `$: ...`");
}

#[test]
fn refuses_what_it_cannot_play() {
    for text in [
        "a: s(\"bd\").every(4, x => x.rev())",
        "a: s(\"bd\") b: s(\"sd\")",
        "a:",
        "a: s(\"bd\").",
        "a: s(\"bd\").lpf",
        "const",
        "const x",
        "const x = 1\nconst x = 2",
        "x = 2",
        "const x = 1/0",
        "const x = \"1 2\" + 1",
        "setcpm(0)",
        "setcpm(\"60\")",
        "setcps(1000)",
        "slider(1, 2, 0)",
        "const x = slider(\"1\")",
        "a: stack(s(\"bd\"), 3)",
        "a: s(\"bd\").s(s(\"sd\"))",
        "/* jamais fermé",
        "a: s(\"bd\") @",
    ] {
        assert!(text.parse::<Song>().is_err(), "{text}");
    }
}

/// Un fichier absurde donne une erreur : il ne bloque pas le jeu, et ne fait pas déborder la pile.
#[test]
fn survives_an_absurd_file() {
    let nested = format!("a: {}1{}", "(".repeat(100_000), ")".repeat(100_000));
    let chained = format!("a: s(\"bd\"){}", ".rev()".repeat(100_000));
    let minus = format!("a: {}1", "-".repeat(100_000));
    let constants: String = (1..10_000).map(|index| format!("const x{index} = {}.fast(1)\n", if index == 1 { "s(\"bd\")".into() } else { format!("x{}", index - 1) })).collect();
    let dense = format!("a: s(\"bd\"){}", ".fast(1000)".repeat(20));
    for text in [&nested, &chained, &minus, &constants, &dense] {
        assert!(text.parse::<Song>().is_err(), "{}", &text[..30]);
    }
}

#[test]
fn loads_a_file() {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/strudel/songs");
    assert_eq!(Song::load(format!("{folder}/techno.strudel")).unwrap().tracks.len(), 3);

    // La cause d'origine reste accessible : ici, celle du système.
    let error = Song::load(format!("{folder}/missing.strudel")).unwrap_err();
    assert!(matches!(error, LoadError::File { .. }) && error.source().is_some());
}
