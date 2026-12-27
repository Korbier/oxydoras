//! Ce qui tourne dans le thread de la carte son : l'addition des morceaux. Rien ici n'alloue, ne libère ou n'attend.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use oxydoras_ext_strudel::live::Engine;
use oxydoras_ext_strudel::synth::Frame;
use rtrb::{Consumer, Producer, PushError, RingBuffer};

/// Deux morceaux se croisent quand le jeu en change. Au-delà de ce nombre, le jeu a sans doute oublié d'en arrêter.
const MAX_SOURCES: usize = 8;

/// Le temps d'un changement de volume, en secondes. Un saut s'entendrait comme un clic.
const VOLUME_TIME: f32 = 0.02;
/// Le temps d'éteindre un morceau : assez long pour ne pas surprendre, et pour croiser le suivant.
const STOP_TIME: f32 = 0.5;

/// Un volume que le jeu change, et que le thread audio suit.
pub(super) struct Fader {
    /// Les bits d'un `f32` : il n'existe pas d'`AtomicF32`.
    volume: AtomicU32,
    stopped: AtomicBool,
    /// Le thread audio a fini avec ce morceau.
    finished: AtomicBool,
}

impl Default for Fader {
    fn default() -> Self {
        Self { volume: AtomicU32::new(1.0f32.to_bits()), stopped: AtomicBool::new(false), finished: AtomicBool::new(false) }
    }
}

// `Relaxed` partout : chaque valeur est seule, elle n'annonce aucune autre donnée à lire ensuite.
impl Fader {
    /// `NaN` ne change rien.
    pub fn set_volume(&self, volume: f32) {
        if !volume.is_nan() {
            self.volume.store(volume.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        }
    }

    pub fn stop(&self) {
        self.stopped.store(true, Ordering::Relaxed);
    }

    pub fn is_stopped(&self) -> bool {
        self.stopped.load(Ordering::Relaxed)
    }

    pub fn finish(&self) {
        self.finished.store(true, Ordering::Relaxed);
    }

    pub fn is_finished(&self) -> bool {
        self.finished.load(Ordering::Relaxed)
    }

    fn target(&self) -> f32 {
        if self.is_stopped() { 0.0 } else { f32::from_bits(self.volume.load(Ordering::Relaxed)) }
    }
}

/// Un morceau dans le thread audio.
pub(super) struct Source {
    engine: Engine,
    fader: Arc<Fader>,
    /// Le volume atteint, qui suit celui du `fader`.
    level: f32,
}

impl Source {
    pub fn new(engine: Engine, fader: Arc<Fader>) -> Self {
        let level = fader.target();
        Self { engine, fader, level }
    }
}

/// Additionne les morceaux.
pub(super) struct Mixer {
    sources: Vec<Source>,
    incoming: Consumer<Source>,
    /// Les morceaux finis repartent d'où ils viennent : les détruire ici libérerait de la mémoire, ce qui peut prendre du temps.
    outgoing: Producer<Source>,
    master: Arc<Fader>,
    level: f32,
    sample_rate: f32,
}

/// L'autre bout des files du [`Mixer`].
pub(super) struct MixerLink {
    incoming: Producer<Source>,
    outgoing: Consumer<Source>,
}

impl MixerLink {
    /// Rend `false` s'il y a déjà trop de morceaux.
    pub fn add(&mut self, source: Source) -> bool {
        self.incoming.push(source).is_ok()
    }

    /// Détruit les morceaux finis.
    pub fn clean_up(&mut self) {
        while self.outgoing.pop().is_ok() {}
    }
}

impl Mixer {
    pub fn new(master: Arc<Fader>, sample_rate: u32) -> (Self, MixerLink) {
        let (to_mixer, incoming) = RingBuffer::new(MAX_SOURCES);
        let (outgoing, from_mixer) = RingBuffer::new(MAX_SOURCES);
        let level = master.target();
        let mixer = Self { sources: Vec::with_capacity(MAX_SOURCES), incoming, outgoing, master, level, sample_rate: sample_rate as f32 };
        (mixer, MixerLink { incoming: to_mixer, outgoing: from_mixer })
    }

    /// Remplit `output` avec la suite du son.
    pub fn fill(&mut self, output: &mut [Frame]) {
        while self.sources.len() < MAX_SOURCES
            && let Ok(source) = self.incoming.pop()
        {
            self.sources.push(source);
        }

        // Sur la pile : ce thread n'a pas le droit d'allouer.
        let mut sound = [Frame::default(); 256];
        for block in output.chunks_mut(sound.len()) {
            block.fill(Frame::default());
            for source in &mut self.sources {
                let sound = &mut sound[..block.len()];
                source.engine.fill(sound);

                let target = source.fader.target();
                let time = if source.fader.is_stopped() { STOP_TIME } else { VOLUME_TIME };
                for (frame, sound) in block.iter_mut().zip(sound) {
                    source.level = approach(source.level, target, 1.0 / (time * self.sample_rate));
                    *frame += *sound * source.level;
                }
            }

            let target = self.master.target();
            for frame in block {
                self.level = approach(self.level, target, 1.0 / (VOLUME_TIME * self.sample_rate));
                *frame = Frame { left: limit(frame.left), right: limit(frame.right) } * self.level;
            }
        }
        self.remove_finished();
    }

    fn remove_finished(&mut self) {
        let mut index = 0;
        while index < self.sources.len() {
            let source = &self.sources[index];
            if !source.fader.is_stopped() || source.level > 0.0 {
                index += 1;
                continue;
            }
            let source = self.sources.swap_remove(index);
            source.fader.finish();
            if let Err(PushError::Full(source)) = self.outgoing.push(source) {
                // On réessaiera au prochain appel. La place vient de se libérer, donc `push` n'alloue pas.
                self.sources.push(source);
                return;
            }
        }
    }
}

/// Fait un pas vers `target`, sans le dépasser.
fn approach(level: f32, target: f32, step: f32) -> f32 {
    level + (target - level).clamp(-step, step)
}

/// Le dernier garde-fou, quand plusieurs morceaux forts s'additionnent. Jusqu'à 0,9, rien ne change ; au-delà, le son n'atteint jamais 1. Une
/// coupure nette ferait un grésillement.
fn limit(sample: f32) -> f32 {
    const KNEE: f32 = 0.9;
    let excess = sample.abs() - KNEE;
    if excess <= 0.0 { sample } else { sample.signum() * (KNEE + (1.0 - KNEE) * (excess / (1.0 - KNEE)).tanh()) }
}

#[cfg(test)]
mod tests {
    use oxydoras_ext_strudel::live::Sequencer;
    use super::*;

    const SAMPLE_RATE: u32 = 48_000;
    const TONE: &str = r#"a: note("c4").s("sine")"#;

    struct Stage {
        mixer: Mixer,
        link: MixerLink,
        sequencers: Vec<Sequencer>,
        master: Arc<Fader>,
    }

    impl Stage {
        fn new() -> Self {
            let master = Arc::new(Fader::default());
            let (mixer, link) = Mixer::new(master.clone(), SAMPLE_RATE);
            Self { mixer, link, sequencers: Vec::new(), master }
        }

        fn add(&mut self, text: &str) -> Arc<Fader> {
            let mut sequencer = Sequencer::new(text.parse().unwrap());
            let fader = Arc::new(Fader::default());
            assert!(self.link.add(Source::new(sequencer.connect(SAMPLE_RATE), fader.clone())));
            self.sequencers.push(sequencer);
            fader
        }

        fn play(&mut self, seconds: f32) -> Vec<Frame> {
            let mut output = vec![Frame::default(); (seconds * SAMPLE_RATE as f32) as usize];
            for block in output.chunks_mut(480) {
                self.sequencers.iter_mut().for_each(Sequencer::advance);
                self.mixer.fill(block);
            }
            output
        }
    }

    fn loudness(frames: &[Frame]) -> f32 {
        (frames.iter().map(|frame| frame.left * frame.left).sum::<f32>() / frames.len() as f32).sqrt()
    }

    fn biggest_jump(frames: &[Frame]) -> f32 {
        frames.windows(2).map(|pair| (pair[1].left - pair[0].left).abs()).fold(0.0, f32::max)
    }

    #[test]
    fn follows_the_volumes_without_a_click() {
        let mut stage = Stage::new();
        let fader = stage.add(TONE);
        let full = stage.play(0.5);

        fader.set_volume(0.5);
        stage.master.set_volume(0.5);
        let change = stage.play(0.1);
        assert!(biggest_jump(&change) <= biggest_jump(&full) * 1.2);
        // La fin de l'attaque et du déclin est passée : le son est stable, à un quart de sa force.
        let quarter = loudness(&stage.play(0.3));
        fader.set_volume(1.0);
        stage.master.set_volume(f32::NAN);
        stage.master.set_volume(7.0);
        stage.play(0.1);
        assert!((quarter / loudness(&stage.play(0.3)) - 0.25).abs() < 0.01);
    }

    /// Le morceau s'éteint en une demi-seconde, puis quitte le thread audio. L'autre continue.
    #[test]
    fn a_stopped_song_fades_out_and_leaves() {
        let mut stage = Stage::new();
        let first = stage.add(TONE);
        let second = stage.add(r#"a: note("g4").s("sine")"#);
        stage.play(0.2);
        first.stop();
        stage.play(0.25);
        assert!(!first.is_finished());
        stage.play(0.3);
        assert!(first.is_finished() && !second.is_finished());
        assert_eq!(stage.mixer.sources.len(), 1);
        assert_eq!(stage.link.outgoing.slots(), 1);
        stage.link.clean_up();
        assert_eq!(stage.link.outgoing.slots(), 0);
        assert!(loudness(&stage.play(0.2)) > 0.05);

        stage.master.stop();
        stage.play(0.03);
        assert_eq!(loudness(&stage.play(0.1)), 0.0);
    }

    /// Trop de morceaux forts à la fois : le son est retenu, jamais coupé net, et les morceaux en trop sont refusés.
    #[test]
    fn survives_too_many_songs() {
        let mut stage = Stage::new();
        for _ in 0..MAX_SOURCES {
            stage.add(r#"a: note("c4").s("sine").gain(4)"#);
        }
        let engine = Sequencer::new(TONE.parse().unwrap()).connect(SAMPLE_RATE);
        assert!(!stage.link.add(Source::new(engine, Arc::new(Fader::default()))));
        let output = stage.play(0.5);
        assert!(output.iter().all(|frame| frame.left.abs() <= 1.0) && loudness(&output) > 0.5);
    }
}
