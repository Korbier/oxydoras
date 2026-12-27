//! L'addition de toutes les notes.

use crate::synth::{Frame, Voice};

/// Le nombre de pistes qu'un [`Mixer`] sait couper séparément.
pub const MAX_TRACKS: usize = 64;

/// Le temps de couper ou de rendre une piste, en secondes. Un arrêt net s'entendrait comme un clic.
const FADE: f32 = 0.01;

/// Un volume qui va vers son but, au lieu d'y sauter.
#[derive(Debug, Clone, Copy)]
struct Level {
    current: f32,
    target: f32,
}

impl Level {
    const FULL: Self = Self { current: 1.0, target: 1.0 };

    /// Le volume dans `frames` échantillons, s'il avance de `step` à chaque échantillon.
    fn after(self, frames: usize, step: f32) -> f32 {
        let distance = self.target - self.current;
        self.current + distance.clamp(-step * frames as f32, step * frames as f32)
    }
}

/// Une voix, et ce qu'il reste à attendre avant son départ.
struct Slot {
    delay: usize,
    voice: Voice,
    track: usize,
    /// Descend quand la voix est arrêtée avant sa fin.
    level: Level,
}

impl Slot {
    fn is_finished(&self) -> bool {
        self.level.current == 0.0 || (self.delay == 0 && self.voice.is_finished())
    }
}

/// Additionne les voix en cours. Le nombre de voix est fixé à la création, donc rien n'est alloué ensuite.
pub struct Mixer {
    slots: Vec<Slot>,
    max_voices: usize,
    tracks: [Level; MAX_TRACKS],
    /// Ce dont un volume change à chaque échantillon.
    step: f32,
}

impl Mixer {
    pub fn new(max_voices: usize, sample_rate: u32) -> Self {
        Self {
            slots: Vec::with_capacity(max_voices),
            max_voices,
            tracks: [Level::FULL; MAX_TRACKS],
            step: 1.0 / (FADE * sample_rate as f32),
        }
    }

    /// Fait partir une voix dans `delay` échantillons. Rend `false` s'il n'y a plus de place : elle est alors perdue.
    ///
    /// # Panics
    ///
    /// Au prochain `fill`, si `track` atteint [`MAX_TRACKS`].
    pub fn start(&mut self, voice: Voice, track: usize, delay: usize) -> bool {
        // Sans cette limite, `push` allouerait une plus grande mémoire.
        let has_room = self.slots.len() < self.max_voices;
        if has_room {
            self.slots.push(Slot { delay, voice, track, level: Level::FULL });
        }
        has_room
    }

    /// Coupe une piste, ou la rend. Ses voix continuent en silence : au retour, elles sont toujours à leur place.
    pub fn set_audible(&mut self, track: usize, audible: bool) {
        self.tracks[track].target = if audible { 1.0 } else { 0.0 };
    }

    /// Les pistes prennent tout de suite le volume demandé. À n'appeler que dans le silence, comme avant la première note.
    pub fn skip_fades(&mut self) {
        for level in &mut self.tracks {
            level.current = level.target;
        }
    }

    /// Arrête les voix d'une piste, même celles qui attendent leur départ. La piste peut aussitôt en recevoir d'autres.
    pub fn stop(&mut self, track: usize) {
        for slot in self.slots.iter_mut().filter(|slot| slot.track == track) {
            slot.level.target = 0.0;
        }
    }

    pub fn is_silent(&self) -> bool {
        self.slots.is_empty()
    }

    /// Remplit `output` avec la suite du son.
    pub fn fill(&mut self, output: &mut [Frame]) {
        output.fill(Frame::default());

        for slot in &mut self.slots {
            let begin = slot.delay.min(output.len());
            slot.delay -= begin;
            for (index, frame) in output.iter_mut().enumerate().skip(begin) {
                if slot.voice.is_finished() {
                    break;
                }
                let next = slot.voice.next_frame();
                let level = self.tracks[slot.track].after(index, self.step) * slot.level.after(index, self.step);
                frame.left += next.left * level;
                frame.right += next.right * level;
            }
            slot.level.current = slot.level.after(output.len(), self.step);
        }
        self.slots.retain(|slot| !slot.is_finished());

        for level in &mut self.tracks {
            level.current = level.after(output.len(), self.step);
        }
        for frame in output {
            *frame = Frame { left: soften(frame.left), right: soften(frame.right) };
        }
    }
}

/// Une limite douce. Jusqu'à 0,7, rien ne change ; au-delà, le son est de plus en plus retenu, et n'atteint jamais 1.
///
/// Une coupure nette à 1 s'entendrait comme un grésillement. C'est le tone mapping du son : ramener ce qui dépasse, sans écraser.
fn soften(sample: f32) -> f32 {
    const KNEE: f32 = 0.7;
    let excess = sample.abs() - KNEE;
    if excess <= 0.0 { sample } else { sample.signum() * (KNEE + (1.0 - KNEE) * (excess / (1.0 - KNEE)).tanh()) }
}
