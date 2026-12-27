//! Exemple : ce qui rend un son moderne. Des ondes larges, un filtre qui bouge, de l'écho, une pièce, de la saturation et du pompage.

use oxydoras_ext_strudel::synth::{Delay, Filter, FilterKind, Frame, Reverb};
use oxydoras_ext_strudel::{Song, live::Sequencer};

const SAMPLE_RATE: u32 = 48_000;

fn render(text: &str) -> Vec<Frame> {
    text.parse::<Song>().unwrap().render(1, SAMPLE_RATE)
}

fn index(time: f32) -> usize {
    (time * SAMPLE_RATE as f32) as usize
}

/// Le volume moyen entre deux instants, en secondes.
fn loudness(frames: &[Frame], begin: f32, end: f32) -> f32 {
    let part = &frames[index(begin)..index(end)];
    (part.iter().map(|frame| (frame.left * frame.left + frame.right * frame.right) / 2.0).sum::<f32>() / part.len() as f32).sqrt()
}

/// Le volume de ce qui est au-dessus de 2 000 Hz.
fn brightness(frames: &[Frame], begin: f32, end: f32) -> f32 {
    let mut filter = Filter::new(FilterKind::HighPass, 2000.0, 0.0, SAMPLE_RATE as f32);
    let high: Vec<Frame> = frames.iter().map(|frame| filter.process(frame.left)).map(|sample| Frame { left: sample, right: sample }).collect();
    loudness(&high, begin, end)
}

fn difference(a: &[Frame], b: &[Frame]) -> f32 {
    a.iter().zip(b).map(|(a, b)| (a.left - b.left).abs().max((a.right - b.right).abs())).fold(0.0, f32::max)
}

/// Un seul échantillon à 1, puis du silence : la réponse montre tout ce que fait un effet.
fn impulse(seconds: f32, mut process: impl FnMut(Frame) -> Frame) -> Vec<Frame> {
    (0..index(seconds)).map(|index| process(if index == 0 { Frame { left: 1.0, right: 1.0 } } else { Frame::default() })).collect()
}

#[test]
fn a_supersaw_is_wide() {
    let sides = |text: &str| render(text)[..index(1.0)].iter().map(|frame| (frame.left - frame.right).abs()).fold(0.0, f32::max);
    assert!(sides(r#"a: note("c3").s("sawtooth")"#) < 1e-6);
    assert!(sides(r#"a: note("c3").s("supersaw")"#) > 0.1);
    assert!(sides(r#"a: note("c3").s("supersaw").spread(0)"#) < 1e-6);

    // Même volume, à peu près, quel que soit le nombre d'ondes.
    let level = |voices: u32| loudness(&render(&format!(r#"a: note("c3").s("supersaw").unison({voices})"#)), 0.2, 1.8);
    assert!((0.6..1.6).contains(&(level(9) / level(1))), "{} et {}", level(9), level(1));
}

/// `lpenv` ouvre le filtre au départ de la note, puis il se referme.
#[test]
fn the_filter_moves() {
    let still = render(r#"a: note("c2").s("sawtooth").lpf(200)"#);
    let moving = render(r#"a: note("c2").s("sawtooth").lpf(200).lpenv(5).lpd(.3)"#);
    assert!(brightness(&moving, 0.0, 0.1) > 5.0 * brightness(&still, 0.0, 0.1));
    assert!(brightness(&moving, 1.0, 1.5) < 1.2 * brightness(&still, 1.0, 1.5));
}

/// Deux octaves au-dessus de la limite, il reste un seizième du son, ou un seizième de ce seizième.
#[test]
fn a_steep_filter_keeps_less_treble() {
    let note = |filter: &str| loudness(&render(&format!(r#"a: note("c6").s("sine"){filter}"#)), 0.5, 1.5);
    let decibels = |kind: &str| 20.0 * (note(&format!(r#".lpf(261.63).ftype("{kind}")"#)) / note("")).log10();
    assert!((decibels("12db") + 24.0).abs() < 1.0, "{}", decibels("12db"));
    assert!((decibels("24db") + 48.0).abs() < 1.0, "{}", decibels("24db"));
}

/// Chaque écho arrive à l'heure, plus faible que le précédent.
#[test]
fn echoes_fade() {
    let mut delay = Delay::new(SAMPLE_RATE);
    delay.set(0.25, 0.5);
    let echo = impulse(1.1, |frame| delay.process(frame));
    assert_eq!(echo.iter().position(|frame| *frame != Frame::default()), Some(12_000));
    assert_eq!(echo[12_000].left, 1.0);

    let levels = [0.25, 0.5, 0.75].map(|time| loudness(&echo, time, time + 0.01));
    assert!(levels[0] > levels[1] && levels[1] > levels[2] && levels[2] > 0.0, "{levels:?}");
}

/// Le temps change pendant qu'un écho sonne : le son glisse, sans claquer.
#[test]
fn changes_the_echo_without_a_click() {
    let mut delay = Delay::new(SAMPLE_RATE);
    delay.set(0.2, 0.5);
    let sine = |index: usize| (index as f32 * 0.03).sin();
    let output: Vec<f32> = (0..48_000)
        .map(|index| {
            if index == 24_000 {
                delay.set(0.31, 0.5);
            }
            delay.process(Frame { left: sine(index), right: 0.0 }).left
        })
        .collect();
    let jump = |range: std::ops::Range<usize>| output[range].windows(2).map(|pair| (pair[1] - pair[0]).abs()).fold(0.0, f32::max);
    assert!(jump(23_990..48_000) < 0.15, "{}", jump(23_990..48_000));
}

/// Après `size` secondes, il reste environ un millième du son : 60 décibels de moins.
#[test]
fn a_room_fades() {
    for size in [0.5, 1.0, 3.0] {
        let mut reverb = Reverb::new(SAMPLE_RATE);
        reverb.set_size(size);
        let room = impulse(size + 0.2, |frame| reverb.process(frame));
        let decibels = 20.0 * (loudness(&room, size, size + 0.1) / loudness(&room, 0.05, 0.15)).log10();
        assert!((-75.0..-40.0).contains(&decibels), "{size} : {decibels}");
        // Les deux oreilles n'entendent pas la même chose.
        assert!(room.iter().any(|frame| (frame.left - frame.right).abs() > 0.01));
    }
}

/// La plus grande pièce, longtemps nourrie, reste stable et finit par se taire.
#[test]
fn a_room_never_explodes() {
    let mut reverb = Reverb::new(SAMPLE_RATE);
    reverb.set_size(10.0);
    let mut noise = oxydoras_ext_strudel::synth::Noise::new(1);
    let loudest = (0..index(5.0)).map(|_| reverb.process(Frame { left: noise.next_sample(), right: noise.next_sample() })).fold(0.0f32, |max, frame| max.max(frame.left.abs()));
    assert!(loudest < 20.0, "{loudest}");
    for _ in 0..index(30.0) {
        reverb.process(Frame::default());
    }
    assert!(reverb.is_silent());
}

/// L'effet continue après la note, puis le morceau finit vraiment.
#[test]
fn effects_outlive_the_note() {
    let dry = render(r#"a: s("rim ~")"#);
    let echo = render(r#"a: s("rim ~").delay(".5:.25:.5")"#);
    let room = render(r#"a: s("rim ~").room("1:2")"#);
    assert_eq!(loudness(&dry, 0.2, 0.4), 0.0);
    assert!(loudness(&echo, 0.25, 0.3) > 0.01);
    assert!(loudness(&room, 0.2, 0.4) > 0.001);
    assert!(echo.len() < index(10.0) && room.len() < index(10.0));
}

/// Une note sans effet ne change pas quand une autre, dans la même orbite, s'en sert.
#[test]
fn only_the_notes_that_ask_get_the_effect() {
    let alone = render(r#"a: s("rim ~")"#);
    let with_silent_echo = render("a: s(\"rim ~\")\nb: s(\"hh ~\").gain(0).delay(1).room(1)");
    assert!(difference(&alone, &with_silent_echo) < 1e-6);
}

#[test]
fn distortion_makes_a_sound_richer() {
    let clean = render(r#"a: note("c3").s("sine")"#);
    let dirty = render(r#"a: note("c3").s("sine").distort(6)"#);
    assert!(brightness(&dirty, 0.5, 1.5) > 20.0 * brightness(&clean, 0.5, 1.5));
    let half = render(r#"a: note("c3").s("sine").distort("6:.5")"#);
    assert!((loudness(&half, 0.5, 1.5) / loudness(&dirty, 0.5, 1.5) - 0.5).abs() < 0.01);
}

/// À chaque coup, l'orbite 2 s'efface, puis revient. L'orbite 1 n'est pas touchée.
#[test]
fn a_kick_ducks_another_orbit() {
    let pad = "pad: note(\"c4\").s(\"sine\").orbit(2)";
    let steady = render(pad);
    // Le coup lui-même est muet, pour n'entendre que son effet. Il tombe à 1 s.
    let ducked = render(&format!("{pad}\nkick: s(\"~ bd\").gain(0).duck(2).duckattack(.2)"));
    let ratio = |begin: f32, end: f32| loudness(&ducked, begin, end) / loudness(&steady, begin, end);
    assert!((ratio(0.5, 0.99) - 1.0).abs() < 0.001);
    assert!(ratio(1.005, 1.03) < 0.15);
    assert!((ratio(1.25, 1.5) - 1.0).abs() < 0.001);

    let half = render(&format!("{pad}\nkick: s(\"~ bd\").gain(0).duck(2).duckdepth(.5)"));
    assert!((loudness(&half, 1.004, 1.014) / loudness(&steady, 1.004, 1.014) - 0.5).abs() < 0.05);
    let elsewhere = render(&format!("{pad}\nkick: s(\"~ bd\").gain(0).duck(3)"));
    assert!(difference(&steady, &elsewhere) < 1e-6);
}

/// La carte son demande des morceaux de taille variable. Les effets, eux, doivent changer à l'échantillon près.
#[test]
fn does_not_depend_on_the_block_size() {
    let song = include_str!("strudel/songs/effects.strudel");
    let play = |block: usize| {
        let mut sequencer = Sequencer::new(song.parse().unwrap());
        let mut engine = sequencer.connect(SAMPLE_RATE);
        let mut output = vec![Frame::default(); index(2.0)];
        for block in output.chunks_mut(block) {
            sequencer.advance();
            engine.fill(block);
        }
        output
    };
    let reference = play(480);
    assert!(loudness(&reference, 0.0, 2.0) > 0.05);
    assert!(play(64) == reference && play(1000) == reference);
}
