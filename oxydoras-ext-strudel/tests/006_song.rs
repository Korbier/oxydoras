//! Exemple : réunir des pistes dans un morceau, le calculer et l'écrire dans un fichier WAV.

use oxydoras_ext_strudel::synth::Frame;
use oxydoras_ext_strudel::{Control, Fraction, Note, Pattern, Song, Track, mini, write_wav};

const SAMPLE_RATE: u32 = 48_000;

fn notes(control: Control, text: &str) -> Pattern<Note> {
    Pattern::notes(control, mini::parse(text).unwrap())
}

/// Le volume moyen entre deux instants, en secondes.
fn loudness(frames: &[Frame], begin: f32, end: f32) -> f32 {
    let index = |time: f32| (time * SAMPLE_RATE as f32) as usize;
    let part = &frames[index(begin)..index(end)];
    (part.iter().map(|frame| frame.left * frame.left).sum::<f32>() / part.len() as f32).sqrt()
}

#[test]
fn plays_notes_on_time() {
    // Un cycle dure deux secondes : la seconde note part à 1 s.
    let frames = Song::new(vec![Track::new("drums", notes(Control::Sound, "~ hh"))]).render(1, SAMPLE_RATE);
    let first = frames.iter().position(|frame| *frame != Frame::default());
    assert!(first.is_some_and(|first| (48_000..48_010).contains(&first)), "{first:?}");
    assert!(loudness(&frames, 1.0, 1.05) > 0.01);
}

#[test]
fn follows_the_tempo() {
    let mut song = Song::new(vec![Track::new("bass", notes(Control::Note, "c2 ~"))]);
    song.cycles_per_second = Fraction::new(2, 1);
    let frames = song.render(1, SAMPLE_RATE);
    assert!(loudness(&frames, 0.1, 0.2) > 0.05);
    assert_eq!(loudness(&frames, 0.35, 0.5), 0.0);
}

/// Le morceau dure ses cycles, plus le temps de laisser finir la dernière note.
#[test]
fn lets_the_last_note_fade() {
    let song = |release| Song::new(vec![Track::new("pad", notes(Control::Note, "c4").with(Control::Release, mini::parse(release).unwrap()))]).render(1, SAMPLE_RATE).len();
    assert!((96_000..99_000).contains(&song("0.01")));
    assert!((144_000..145_000).contains(&song("1")));
}

#[test]
fn adds_up_the_tracks() {
    let (kick, bass) = (notes(Control::Sound, "bd*4"), notes(Control::Note, "c2 eb2"));
    let render = |tracks| Song::new(tracks).render(1, SAMPLE_RATE);
    let both = render(vec![Track::new("kick", kick.clone()), Track::new("bass", bass.clone())]);
    assert!(loudness(&both, 0.0, 2.0) > loudness(&render(vec![Track::new("kick", kick)]), 0.0, 2.0));
    assert!(loudness(&both, 0.0, 2.0) > loudness(&render(vec![Track::new("bass", bass)]), 0.0, 2.0));
    // Sans aucune piste, c'est deux secondes de silence.
    assert_eq!(loudness(&render(Vec::new()), 0.0, 2.0), 0.0);
}

#[test]
fn writes_a_wav_file() {
    let mut file = Vec::new();
    write_wav(&mut file, &[Frame { left: 0.0, right: 1.0 }, Frame { left: -1.0, right: 5.0 }], SAMPLE_RATE).unwrap();
    assert_eq!(file.len(), 44 + 8);
    assert_eq!((&file[..4], &file[8..16], &file[36..40]), (b"RIFF".as_slice(), b"WAVEfmt ".as_slice(), b"data".as_slice()));
    assert_eq!(u32::from_le_bytes(file[4..8].try_into().unwrap()), 44); // la taille du fichier, moins ses 8 premiers octets

    let samples: Vec<i16> = file[44..].as_chunks().0.iter().map(|bytes| i16::from_le_bytes(*bytes)).collect();
    // Ce qui dépasse est ramené à la limite, au lieu de passer du plus fort au plus faible.
    assert_eq!(samples, [0, 32767, -32767, 32767]);
}
