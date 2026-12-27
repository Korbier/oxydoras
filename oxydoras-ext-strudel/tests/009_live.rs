//! Exemple : jouer un morceau au fur et à mesure, en changeant ses pistes, ses paramètres et son texte. Sans thread ni carte son, donc chaque
//! échantillon est prévisible.

use oxydoras_ext_strudel::live::{Engine, Sequencer};
use oxydoras_ext_strudel::synth::Frame;
use oxydoras_ext_strudel::{Fraction, Song};

const SAMPLE_RATE: u32 = 48_000;
/// 10 ms, comme le demande une carte son.
const BLOCK: usize = 480;

/// Joue le rôle des deux threads : le séquenceur prend de l'avance, puis la carte son réclame sa part.
fn play(sequencer: &mut Sequencer, engine: &mut Engine, seconds: f32) -> Vec<Frame> {
    let mut output = vec![Frame::default(); (seconds * SAMPLE_RATE as f32) as usize];
    for block in output.chunks_mut(BLOCK) {
        sequencer.advance();
        engine.fill(block);
    }
    output
}

fn start(text: &str) -> (Sequencer, Engine) {
    let mut sequencer = Sequencer::new(text.parse().unwrap());
    let engine = sequencer.connect(SAMPLE_RATE);
    (sequencer, engine)
}

fn loudness(frames: &[Frame]) -> f32 {
    (frames.iter().map(|frame| frame.left * frame.left).sum::<f32>() / frames.len() as f32).sqrt()
}

/// Le plus grand saut entre deux échantillons : un clic en est un énorme.
fn biggest_jump(frames: &[Frame]) -> f32 {
    frames.windows(2).map(|pair| (pair[1].left - pair[0].left).abs()).fold(0.0, f32::max)
}

/// Les instants où un son part, au dixième de seconde.
fn onsets(frames: &[Frame]) -> Vec<usize> {
    let loud: Vec<bool> = frames.chunks(4800).map(|chunk| loudness(chunk) > 0.01).collect();
    (0..loud.len()).filter(|&index| loud[index] && (index == 0 || !loud[index - 1])).collect()
}

/// Demander le morceau par petits bouts ne change rien : ni note perdue, ni note jouée deux fois, ni décalage.
#[test]
fn sounds_like_the_whole_song() {
    for text in [include_str!("strudel/songs/techno.strudel"), include_str!("strudel/songs/curves.strudel"), include_str!("strudel/songs/time.strudel"), include_str!("strudel/songs/effects.strudel")] {
        let mut song: Song = text.parse().unwrap();
        song.tracks.iter_mut().for_each(|track| track.muted = false);
        let whole = song.render(4, SAMPLE_RATE);

        let mut sequencer = Sequencer::new(song);
        let mut engine = sequencer.connect(SAMPLE_RATE);
        let live = play(&mut sequencer, &mut engine, 4.0);
        assert!(loudness(&live) > 0.01);
        assert!(live[..] == whole[..live.len()], "{text}");
    }
}

#[test]
fn mutes_a_track_without_a_click() {
    let (mut sequencer, mut engine) = start(r#"pad: note("c2").s("sine")"#);
    let controls = sequencer.controls().clone();
    let before = play(&mut sequencer, &mut engine, 1.0);

    controls.set_track("pad", false);
    let fading = play(&mut sequencer, &mut engine, 0.02);
    assert!(biggest_jump(&fading) <= biggest_jump(&before) * 1.5);
    assert_eq!(loudness(&play(&mut sequencer, &mut engine, 0.3)), 0.0);

    // La note n'a pas cessé d'avancer : elle revient au milieu, sans attendre la suivante.
    controls.set_track("pad", true);
    let back = play(&mut sequencer, &mut engine, 0.3);
    assert!(biggest_jump(&back) <= biggest_jump(&before) * 1.5);
    assert!(loudness(&back[BLOCK..]) > 0.05);
}

#[test]
fn starts_with_a_muted_track() {
    let (mut sequencer, mut engine) = start(r#"_drums: s("bd*4")"#);
    assert_eq!(loudness(&play(&mut sequencer, &mut engine, 1.0)), 0.0);
    sequencer.controls().set_track("drums", true);
    assert!(loudness(&play(&mut sequencer, &mut engine, 1.0)) > 0.05);
}

/// Un paramètre s'entend sur les notes suivantes, moins de 150 ms plus tard.
#[test]
fn changes_a_parameter() {
    let (mut sequencer, mut engine) = start(
        r#"const volume = slider(0, 0, 1)
beep: note("c4*16").s("sine").gain(volume)"#,
    );
    assert_eq!(loudness(&play(&mut sequencer, &mut engine, 0.5)), 0.0);
    sequencer.controls().set_param("volume", 1.0);
    assert!(loudness(&play(&mut sequencer, &mut engine, 0.25)[7200..]) > 0.05);
}

/// Le nouveau morceau prend la suite : le cycle en cours ne repart pas du début.
#[test]
fn replaces_the_song() {
    let (mut sequencer, mut engine) = start(r#"drums: s("rim ~ ~ ~")"#);
    // Un cycle dure 2 s. Le remplacement tombe à 0,5 s, soit 0,6 s avec l'avance déjà envoyée.
    assert_eq!(onsets(&play(&mut sequencer, &mut engine, 0.5)), [0]);
    sequencer.replace(r#"drums: s("rim ~ rim ~")"#.parse().unwrap());
    assert_eq!(onsets(&play(&mut sequencer, &mut engine, 2.0)), [5, 15]);
}

/// Au changement de tempo, ce qui reste du cycle se joue à la nouvelle vitesse.
#[test]
fn changes_the_tempo() {
    let (mut sequencer, mut engine) = start(r#"drums: s("rim rim")"#);
    play(&mut sequencer, &mut engine, 0.4);
    let mut faster: Song = r#"drums: s("rim rim")"#.parse().unwrap();
    faster.cycles_per_second = Fraction::ONE;
    sequencer.replace(faster);
    // À 0,5 s, un quart du premier cycle est envoyé. Le quart suivant dure 0,25 s, puis il y a un coup toutes les 0,5 s.
    assert_eq!(onsets(&play(&mut sequencer, &mut engine, 1.5)), [3, 8, 13]);
}

#[test]
fn a_removed_track_fades_out() {
    let (mut sequencer, mut engine) = start(
        r#"pad: note("c2").s("sine")
drums: s("bd ~")"#,
    );
    let before = play(&mut sequencer, &mut engine, 1.0);
    // Une autre piste prend aussitôt sa place.
    sequencer.replace(
        r#"drums: s("bd ~")
_lead: note("c5")"#
            .parse()
            .unwrap(),
    );
    let after = play(&mut sequencer, &mut engine, 0.5);
    assert!(biggest_jump(&after) <= biggest_jump(&before) * 1.5);
    assert_eq!(loudness(&after[BLOCK * 2..]), 0.0);
}

/// Le jeu garde la main sur ce qu'il a changé, tant que le fichier ne dit rien de nouveau.
#[test]
fn keeps_the_changes_of_the_game() {
    let song = |lead: &str, tension: f32| -> Song { format!("const tension = slider({tension}, 0, 1)\nbass: note(\"c2\")\n{lead}: note(\"c5\")").parse().unwrap() };
    let mut sequencer = Sequencer::new(song("_lead", 0.25));
    let controls = sequencer.controls().clone();
    let state = || (controls.tracks().iter().map(|track| track.audible).collect::<Vec<_>>(), controls.params()[0].get());
    assert_eq!(state(), (vec![true, false], 0.25));

    controls.set_track("bass", false);
    controls.set_track("lead", true);
    controls.set_param("tension", 0.75);
    sequencer.replace(song("_lead", 0.25));
    assert_eq!(state(), (vec![false, true], 0.75));

    // Dans le fichier, `lead` et `tension` changent : c'est ce qu'on veut entendre. `bass` n'a pas bougé.
    sequencer.replace(song("lead", 0.5));
    assert_eq!(state(), (vec![false, true], 0.5));
    sequencer.replace(song("_lead", 0.5));
    assert_eq!(state(), (vec![false, false], 0.5));

    // Un nom inconnu ne dérange personne.
    controls.set_track("unknown", false);
    controls.set_param("unknown", 1.0);
    assert_eq!(state(), (vec![false, false], 0.5));
}

/// Un casque débranché, puis une autre sortie, à une autre fréquence : le morceau continue où il en était.
#[test]
fn survives_a_new_output() {
    let (mut sequencer, mut engine) = start(r#"drums: s("rim ~ ~ rim")"#);
    assert_eq!(onsets(&play(&mut sequencer, &mut engine, 0.9)), [0]);
    // À 24 000 Hz, tout dure deux fois plus d'échantillons « de 48 000 Hz ». Il reste 0,5 s avant le second coup.
    let mut engine = sequencer.connect(SAMPLE_RATE / 2);
    assert_eq!(onsets(&play(&mut sequencer, &mut engine, 0.4)), [2]);
}

/// Bien plus de notes que la file n'en contient : certaines se perdent, mais la musique continue.
#[test]
fn survives_too_many_notes() {
    let (mut sequencer, mut engine) = start(
        r#"setcps(20)
drums: s("hh*1000").fast(10)
lead: note("c4")"#,
    );
    assert!(loudness(&play(&mut sequencer, &mut engine, 0.5)) > 0.01);
    sequencer.replace(r#"_lead: note("c4")"#.parse().unwrap());
    play(&mut sequencer, &mut engine, 0.5);
    assert_eq!(loudness(&play(&mut sequencer, &mut engine, 0.5)), 0.0);
}
