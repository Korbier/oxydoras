//! Compare des morceaux entiers à ce que joue le vrai Strudel : chaque note, son instant et ses réglages.
//!
//! Les morceaux sont dans `strudel/songs`. À côté de chacun, un `.txt` contient les réponses de Strudel, écrites par `strudel/generate-songs.mjs`.

use std::collections::HashMap;

use oxydoras_music::{Atom, Control, Event, Fraction, Note, Song, Span};

const CYCLES: i64 = 6;

/// La note que Strudel décrit par `s=bd gain=0.5` : la nôtre par défaut, avec ces réglages.
fn expected_note(settings: &[&str]) -> Note {
    let mut note = Note::default();
    for setting in settings {
        let (name, value) = setting.split_once('=').expect("un réglage et sa valeur");
        let value = value.parse().map_or_else(|_| Atom::Word(value.into()), |number| Atom::Number(Fraction::from_f64(number)));
        let control: Control = match name {
            // Strudel nomme ses réglages autrement que ses fonctions.
            "cutoff" => Control::LowPass,
            "hcutoff" => Control::HighPass,
            name => name.parse().unwrap_or_else(|()| panic!("réglage inconnu : {name}")),
        };
        control.read(&value).unwrap_or_else(|| panic!("valeur inconnue : {setting}")).apply(&mut note);
    }
    note
}

/// Les nombres décimaux des deux programmes diffèrent un peu, loin derrière la virgule.
fn is_same(a: &Note, b: &Note) -> bool {
    let numbers = |note: &Note| [note.pitch, note.gain, note.pan, note.attack, note.decay, note.sustain, note.release, note.low_pass.unwrap_or(-1.0), note.low_pass_resonance, note.high_pass.unwrap_or(-1.0)];
    a.instrument == b.instrument && numbers(a).into_iter().zip(numbers(b)).all(|(a, b)| (a - b).abs() < 0.01)
}

fn compare(text: &str, expected: &str) {
    let song: Song = text.parse().unwrap();

    let mut expected_notes: HashMap<&str, Vec<(&str, &str, Note)>> = HashMap::new();
    for line in expected.lines() {
        let words: Vec<&str> = line.split(' ').collect();
        if words[0] == "cps" {
            assert!((song.cycles_per_second.to_f64() - words[1].parse::<f64>().unwrap()).abs() < 1e-9);
        } else {
            expected_notes.entry(words[0].trim_start_matches('_')).or_default().push((words[1], words[2], expected_note(&words[3..])));
        }
    }
    assert_eq!(song.tracks.len(), expected_notes.len());

    for track in &song.tracks {
        let mut expected = expected_notes.remove(track.name.as_str()).unwrap_or_else(|| panic!("piste en trop : {}", track.name));
        let events = track.notes.query(Span::new(0.into(), CYCLES.into()));
        for event in events.iter().filter(|event| Event::has_onset(event)) {
            let (begin, end) = (event.whole.begin.to_string(), event.whole.end.to_string());
            let found = expected.iter().position(|(b, e, note)| (*b, *e) == (begin.as_str(), end.as_str()) && is_same(note, &event.value));
            let found = found.unwrap_or_else(|| panic!("{} : Strudel ne joue pas {event:?}", track.name));
            expected.swap_remove(found);
        }
        assert!(expected.is_empty(), "{} : il manque {expected:?}", track.name);
    }
}

#[test]
fn plays_a_techno_song() {
    compare(include_str!("strudel/songs/techno.strudel"), include_str!("strudel/songs/techno.txt"));
}

#[test]
fn follows_curves() {
    compare(include_str!("strudel/songs/curves.strudel"), include_str!("strudel/songs/curves.txt"));
}

#[test]
fn changes_time() {
    compare(include_str!("strudel/songs/time.strudel"), include_str!("strudel/songs/time.txt"));
}

#[test]
fn computes_with_numbers() {
    compare(include_str!("strudel/songs/numbers.strudel"), include_str!("strudel/songs/numbers.txt"));
}
