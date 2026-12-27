//! Compare la mini-notation à celle du vrai Strudel, sur `strudel/patterns.txt`.
//!
//! `strudel/expected.txt` contient ses réponses pour six cycles, écrites une fois pour toutes par `strudel/generate.mjs`.

use oxydoras_ext_strudel::{Atom, Event, Span, mini};

const CYCLES: i64 = 6;

/// La même forme que dans `expected.txt`.
fn describe(event: &Event<Atom>) -> String {
    format!("{} {} {} {} {}", event.whole.begin, event.whole.end, event.part.begin, event.part.end, event.value)
}

#[test]
fn plays_the_same_events_as_strudel() {
    let mut differences = Vec::new();
    let mut count = 0;

    for section in include_str!("strudel/expected.txt").split("# ").skip(1) {
        let (text, expected) = section.split_once('\n').expect("un motif, puis ses événements");
        let mut expected: Vec<String> = expected.lines().map(String::from).collect();

        let pattern = mini::parse(text).unwrap_or_else(|error| panic!("{text} : {error}"));
        let mut events: Vec<String> = pattern.query(Span::new(0.into(), CYCLES.into())).iter().map(describe).collect();

        expected.sort();
        events.sort();
        if events != expected {
            differences.push(format!("{text}\n  Strudel : {expected:?}\n  ici     : {events:?}"));
        }
        count += 1;
    }

    assert_eq!(count, include_str!("strudel/patterns.txt").lines().count(), "relance generate.mjs : patterns.txt a changé");
    assert!(differences.is_empty(), "{} motifs différents :\n{}", differences.len(), differences.join("\n"));
}
