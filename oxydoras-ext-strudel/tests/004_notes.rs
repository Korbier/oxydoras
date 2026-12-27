//! Exemple : transformer des motifs en notes, et leur ajouter des réglages.

use oxydoras_ext_strudel::synth::{Drum, Waveform};
use oxydoras_ext_strudel::{Atom, Control, Event, Instrument, Note, Pattern, Span, mini};

fn pattern(text: &str) -> Pattern<Atom> {
    mini::parse(text).unwrap()
}

/// Les notes du premier cycle, dans l'ordre.
fn played(notes: &Pattern<Note>) -> Vec<Note> {
    let mut events = notes.query(Span::cycle(0));
    events.retain(Event::has_onset);
    events.sort_by_key(|event| event.whole.begin);
    events.into_iter().map(|event| event.value).collect()
}

fn pitches(text: &str) -> Vec<f32> {
    played(&Pattern::notes(Control::Note, pattern(text))).iter().map(|note| note.pitch).collect()
}

#[test]
fn reads_note_names() {
    assert_eq!(pitches("c4 a4 eb2 c#4 cs4 60"), [60.0, 69.0, 39.0, 61.0, 61.0, 60.0]);
    // Sans octave, c'est la troisième, comme dans Strudel.
    assert_eq!(pitches("a A"), [57.0, 57.0]);
    // Le `b` seul est la note si, et le second un bémol.
    assert_eq!(pitches("b3 bb3 cb4"), [59.0, 58.0, 59.0]);
    // Ce qui n'est pas une note ne joue rien.
    assert_eq!(pitches("h4 c99 c-9 sawtooth"), []);

    assert_eq!(Note { pitch: 69.0, ..Note::default() }.frequency(), 440.0);
    assert!((Note { pitch: 60.0, ..Note::default() }.frequency() - 261.63).abs() < 0.01);
}

#[test]
fn adds_settings() {
    let notes = Pattern::notes(Control::Note, pattern("c2 eb2")).with(Control::Sound, pattern("sawtooth")).with(Control::LowPass, pattern("400 800"));
    let notes = played(&notes);
    assert!(notes.iter().all(|note| note.instrument == Instrument::Wave(Waveform::Sawtooth)));
    assert_eq!(notes.iter().map(|note| note.low_pass).collect::<Vec<_>>(), [Some(400.0), Some(800.0)]);
}

/// Les résultats sont ceux de `note("c4 e4").s("sawtooth square triangle")` et de `note("c4*3").lpf("400 ~")` dans Strudel.
#[test]
fn keeps_the_rhythm_of_the_notes() {
    let notes = Pattern::notes(Control::Note, pattern("c4 e4")).with(Control::Sound, pattern("sawtooth square triangle"));
    assert_eq!(notes.query(Span::cycle(0)).len(), 4);
    assert_eq!(played(&notes).iter().map(|note| note.instrument).collect::<Vec<_>>(), [Instrument::Wave(Waveform::Sawtooth), Instrument::Wave(Waveform::Square)]);

    let notes = Pattern::notes(Control::Note, pattern("c4*3")).with(Control::LowPass, pattern("400 ~"));
    assert_eq!(played(&notes).len(), 2);
}

#[test]
fn reads_drums_with_their_volume() {
    let notes = played(&Pattern::notes(Control::Sound, pattern("bd sd:2 hh:0:0.5 unknown")));
    assert_eq!(notes.iter().map(|note| (note.instrument, note.gain)).collect::<Vec<_>>(), [(Instrument::Drum(Drum::Kick), 1.0), (Instrument::Drum(Drum::Snare), 1.0), (Instrument::Drum(Drum::ClosedHat), 0.5)]);
}

/// Un paramètre poussé trop loin s'arrête à la limite, et un mot à la place d'un nombre ne change rien.
#[test]
fn survives_meaningless_values() {
    let notes = played(&Pattern::notes(Control::Sound, pattern("bd")).with(Control::Gain, pattern("1000")).with(Control::Pan, pattern("-3")).with(Control::Attack, pattern("hello")));
    assert_eq!((notes[0].gain, notes[0].pan, notes[0].attack), (4.0, 0.0, Note::default().attack));
}
