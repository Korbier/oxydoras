//! Exemple : calculer un son, échantillon par échantillon, et vérifier ce qu'il contient.

use std::f32::consts::TAU;

use oxydoras_ext_strudel::synth::{Drum, Envelope, Filter, FilterKind, Frame, Mixer, Oscillator, Voice, Waveform};
use oxydoras_ext_strudel::{Instrument, Note};

const SAMPLE_RATE: f32 = 48_000.0;

fn wave(waveform: Waveform, frequency: f32) -> Vec<f32> {
    let mut oscillator = Oscillator::new(waveform, frequency, SAMPLE_RATE, 1);
    (0..48_000).map(|_| oscillator.next_sample()).collect()
}

/// La force d'une fréquence dans un son d'une seconde : 1 pour un sinus de cette fréquence.
fn strength(samples: &[f32], frequency: f32) -> f32 {
    let (mut re, mut im) = (0.0f64, 0.0f64);
    for (index, sample) in samples.iter().enumerate() {
        let angle = f64::from(TAU) * f64::from(frequency) * index as f64 / f64::from(SAMPLE_RATE);
        re += f64::from(*sample) * angle.cos();
        im += f64::from(*sample) * angle.sin();
    }
    (re.hypot(im) * 2.0 / samples.len() as f64) as f32
}

/// La puissance moyenne, proche du volume entendu.
fn loudness(samples: &[f32]) -> f32 {
    (samples.iter().map(|sample| sample * sample).sum::<f32>() / samples.len() as f32).sqrt()
}

fn play(note: &Note, duration: f32) -> Vec<Frame> {
    let mut voice = Voice::new(note, duration, SAMPLE_RATE, 1);
    let mut frames = Vec::new();
    while !voice.is_finished() {
        frames.push(voice.next_frame());
    }
    frames
}

#[test]
fn gives_each_waveform_its_harmonics() {
    let sine = wave(Waveform::Sine, 441.0);
    assert!((strength(&sine, 441.0) - 1.0).abs() < 0.01 && strength(&sine, 882.0) < 0.01);

    // En théorie, l'harmonique n d'une dent de scie vaut 2/πn. Le carré et le triangle n'ont que les impaires.
    let saw = wave(Waveform::Sawtooth, 441.0);
    for harmonic in 1..=5 {
        let expected = 2.0 / (std::f32::consts::PI * harmonic as f32);
        assert!((strength(&saw, 441.0 * harmonic as f32) - expected).abs() < 0.02, "harmonique {harmonic}");
    }
    for waveform in [Waveform::Square, Waveform::Triangle] {
        let samples = wave(waveform, 441.0);
        assert!(strength(&samples, 882.0) < 0.01 && strength(&samples, 1323.0) > 0.05, "{waveform:?}");
    }
}

/// Une dent de scie à 5 000 Hz a une harmonique à 25 000 Hz, impossible à représenter : sans précaution, elle s'entend à 23 000 Hz, et les
/// suivantes de plus en plus bas. La quinzième revient à 21 000 Hz, la dix-neuvième à 1 000 Hz.
#[test]
fn avoids_aliasing() {
    let naive: Vec<f32> = (0..48_000).map(|index| 2.0 * (index as f32 * 5000.0 / SAMPLE_RATE).fract() - 1.0).collect();
    let smooth = wave(Waveform::Sawtooth, 5000.0);
    for false_note in [1000.0, 2000.0, 3000.0] {
        let (before, after) = (strength(&naive, false_note), strength(&smooth, false_note));
        assert!(after < before / 5.0, "{false_note} Hz : {before} sans correction, {after} avec");
    }
}

#[test]
fn follows_the_envelope() {
    let envelope = Envelope::new(0.1, 0.2, 0.5, 0.3, 1.0);
    assert_eq!(envelope.level(0.0), 0.0);
    assert!((envelope.level(0.05) - 0.5).abs() < 0.001); // à mi-montée
    assert!((envelope.level(0.1) - 1.0).abs() < 0.001); // en haut
    assert!((envelope.level(0.9) - 0.5).abs() < 0.001); // tenue
    assert!(envelope.level(1.1) < 0.25); // s'éteint
    assert!(!envelope.is_finished(1.29) && envelope.is_finished(1.31));

    // Finie avant d'être montée : elle s'éteint depuis où elle est, sans saut.
    let short = Envelope::new(1.0, 0.1, 1.0, 0.1, 0.2);
    assert!((short.level(0.199) - short.level(0.201)).abs() < 0.03);
}

#[test]
fn filters_frequencies() {
    let filtered = |kind, frequency| {
        let mut filter = Filter::new(kind, 1000.0, 0.0, SAMPLE_RATE);
        let samples: Vec<f32> = wave(Waveform::Sine, frequency).into_iter().map(|sample| filter.process(sample)).collect();
        strength(&samples, frequency)
    };
    // Une octave plus loin, il reste environ un quart ; à la limite, 0,7.
    assert!(filtered(FilterKind::LowPass, 100.0) > 0.98);
    assert!((filtered(FilterKind::LowPass, 1000.0) - 0.707).abs() < 0.01);
    assert!((filtered(FilterKind::LowPass, 2000.0) - 0.24).abs() < 0.02);
    assert!(filtered(FilterKind::HighPass, 10_000.0) > 0.98);
    assert!((filtered(FilterKind::HighPass, 500.0) - 0.24).abs() < 0.02);
}

/// Les réglages les plus extrêmes ne donnent jamais un son infini, qui rendrait tout le mélange muet.
#[test]
fn stays_finite() {
    for frequency in [0.0, 20.0, 24_000.0, f32::MAX] {
        for resonance in [0.0, 40.0] {
            let mut filter = Filter::new(FilterKind::LowPass, frequency, resonance, SAMPLE_RATE);
            assert!(wave(Waveform::WhiteNoise, 0.0).into_iter().all(|sample| filter.process(sample).is_finite()), "{frequency} Hz, {resonance} dB");
        }
    }
}

/// Un saut brusque du son s'entend comme un clic. Une note pure n'en a ni au début, ni à la fin.
#[test]
fn does_not_click() {
    let note = Note { instrument: Instrument::Wave(Waveform::Sine), attack: 0.0, release: 0.0, ..Note::default() };
    let frames = play(&note, 0.1234);
    let biggest_step = frames.windows(2).map(|pair| (pair[1].left - pair[0].left).abs()).fold(0.0, f32::max);
    assert!(biggest_step < 0.02, "saut de {biggest_step}");
    assert!(frames[0].left.abs() < 0.001 && frames.last().unwrap().left.abs() < 0.001);
}

#[test]
fn plays_every_drum() {
    for drum in [Drum::Kick, Drum::Snare, Drum::ClosedHat, Drum::OpenHat, Drum::Clap, Drum::Rim] {
        // La durée de la note ne compte pas.
        let note = Note { instrument: Instrument::Drum(drum), ..Note::default() };
        let samples: Vec<f32> = play(&note, 0.001).iter().map(|frame| frame.left).collect();
        assert_eq!(samples.len(), play(&note, 10.0).len());

        let peak = samples.iter().fold(0.0f32, |peak, sample| peak.max(sample.abs()));
        assert!((0.05..1.0).contains(&peak), "{drum:?} : {peak}");
        assert!(samples.last().unwrap().abs() < 0.001, "{drum:?} finit par un clic");
    }
}

#[test]
fn moves_between_the_ears() {
    let play = |pan| play(&Note { pan, ..Note::default() }, 0.5).iter().map(|frame| (frame.left, frame.right)).unzip::<_, _, Vec<f32>, Vec<f32>>();
    let (left, right) = play(0.0);
    assert!(loudness(&left) > 0.05 && loudness(&right) < 1e-6);
    let (left, right) = play(0.5);
    assert!((loudness(&left) - loudness(&right)).abs() < 1e-6);
}

#[test]
fn never_goes_past_the_limit() {
    let mut mixer = Mixer::new(50, 48_000);
    let loud = Note { gain: 4.0, instrument: Instrument::Wave(Waveform::Square), ..Note::default() };
    for _ in 0..50 {
        assert!(mixer.start(Voice::new(&loud, 0.1, SAMPLE_RATE, 1), 0, 0));
    }
    // Plus de place : la voix est refusée, sans rien allouer.
    assert!(!mixer.start(Voice::new(&loud, 0.1, SAMPLE_RATE, 1), 0, 0));

    let mut output = vec![Frame::default(); 48_000];
    mixer.fill(&mut output);
    assert!(output.iter().all(|frame| frame.left.abs() <= 1.0 && frame.right.abs() <= 1.0));
    assert!(mixer.is_silent());
}

/// La carte son demande des morceaux de taille variable : le résultat ne doit pas en dépendre.
#[test]
fn does_not_depend_on_the_block_size() {
    let render = |block: usize| {
        let mut mixer = Mixer::new(4, 48_000);
        mixer.start(Voice::new(&Note::default(), 0.05, SAMPLE_RATE, 1), 0, 100);
        mixer.start(Voice::new(&Note { instrument: Instrument::Drum(Drum::Snare), ..Note::default() }, 0.05, SAMPLE_RATE, 1), 1, 777);
        let mut output = vec![Frame::default(); 9600];
        output.chunks_mut(block).for_each(|chunk| mixer.fill(chunk));
        output
    };
    let whole = render(9600);
    assert!(whole[..100].iter().all(|frame| *frame == Frame::default()) && whole[200] != Frame::default());
    assert!(render(1) == whole && render(100) == whole && render(512) == whole);
}
