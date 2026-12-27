//! L'addition de toutes les notes.

use crate::synth::orbit::{BLOCK, Orbit};
use crate::synth::{Frame, Voice};

/// Le nombre de pistes qu'un [`Mixer`] sait couper séparément.
pub const MAX_TRACKS: usize = 64;

/// Le nombre d'orbites. Chacune réserve environ un mégaoctet pour son écho.
pub const MAX_ORBITS: usize = 12;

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
    /// Son départ a réglé les effets de son orbite.
    started: bool,
}

impl Slot {
    fn is_finished(&self) -> bool {
        self.level.current == 0.0 || (self.delay == 0 && self.voice.is_finished())
    }
}

/// Additionne les voix en cours, orbite par orbite. Tout est réservé à la création, donc rien n'est alloué ensuite.
pub struct Mixer {
    slots: Vec<Slot>,
    max_voices: usize,
    orbits: Vec<Orbit>,
    tracks: [Level; MAX_TRACKS],
    master: Level,
    /// Ce dont un volume change à chaque échantillon.
    step: f32,
    sample_rate: f32,
}

impl Mixer {
    pub fn new(max_voices: usize, sample_rate: u32) -> Self {
        Self {
            slots: Vec::with_capacity(max_voices),
            max_voices,
            orbits: (0..MAX_ORBITS).map(|_| Orbit::new(sample_rate)).collect(),
            tracks: [Level::FULL; MAX_TRACKS],
            master: Level::FULL,
            step: 1.0 / (FADE * sample_rate as f32),
            sample_rate: sample_rate as f32,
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
            self.slots.push(Slot { delay, voice, track, level: Level::FULL, started: false });
        }
        has_room
    }

    /// Coupe une piste, ou la rend. Ses voix continuent en silence : au retour, elles sont toujours à leur place. Son écho, lui, finit de sonner.
    pub fn set_audible(&mut self, track: usize, audible: bool) {
        self.tracks[track].target = if audible { 1.0 } else { 0.0 };
    }

    /// Éteint tout, échos compris, avant de fermer la sortie son.
    pub fn fade_out(&mut self) {
        self.master.target = 0.0;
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

    /// Plus aucune note, ni aucun écho.
    pub fn is_silent(&self) -> bool {
        self.slots.is_empty() && self.orbits.iter().all(Orbit::is_silent)
    }

    /// Remplit `output` avec la suite du son.
    pub fn fill(&mut self, output: &mut [Frame]) {
        output.fill(Frame::default());

        let mut rest = output;
        while !rest.is_empty() {
            // Un bloc s'arrête juste avant la prochaine note : elle peut alors changer les réglages de son orbite à l'échantillon près.
            let next_start = self.slots.iter().map(|slot| slot.delay).filter(|delay| *delay > 0).min().unwrap_or(BLOCK);
            let (block, others) = rest.split_at_mut(rest.len().min(BLOCK).min(next_start));
            self.fill_block(block);
            rest = others;
        }
    }

    /// Ici, une voix joue pendant tout le bloc, ou pas du tout.
    fn fill_block(&mut self, output: &mut [Frame]) {
        for slot in &mut self.slots {
            if slot.delay > 0 {
                slot.delay -= output.len();
            } else {
                if !slot.started {
                    slot.started = true;
                    // Une piste coupée ne se fait pas entendre par son effet sur les autres.
                    if self.tracks[slot.track].target > 0.0 {
                        start_effects(&mut self.orbits, &slot.voice, self.sample_rate);
                    }
                }

                let effects = *slot.voice.effects();
                let orbit = &mut self.orbits[effects.orbit - 1];
                for index in 0..output.len() {
                    if slot.voice.is_finished() {
                        break;
                    }
                    let level = self.tracks[slot.track].after(index, self.step) * slot.level.after(index, self.step);
                    orbit.add(index, slot.voice.next_frame() * level, &effects);
                }
            }
            slot.level.current = slot.level.after(output.len(), self.step);
        }
        self.slots.retain(|slot| !slot.is_finished());

        for orbit in &mut self.orbits {
            orbit.drain(output);
        }
        for (index, frame) in output.iter_mut().enumerate() {
            let level = self.master.after(index, self.step);
            *frame = Frame { left: soften(frame.left), right: soften(frame.right) } * level;
        }
        for level in self.tracks.iter_mut().chain([&mut self.master]) {
            level.current = level.after(output.len(), self.step);
        }
    }
}

fn start_effects(orbits: &mut [Orbit], voice: &Voice, sample_rate: f32) {
    orbits[voice.effects().orbit - 1].configure(voice.effects());
    for (index, orbit) in orbits.iter_mut().enumerate() {
        if voice.duck().orbits >> index & 1 == 1 {
            orbit.duck(voice.duck(), sample_rate);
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
