//! L'addition de toutes les notes.

use crate::synth::{Frame, Voice};

/// Une voix, et ce qu'il reste à attendre avant son départ.
struct Slot {
    delay: usize,
    voice: Voice,
}

/// Additionne les voix en cours. Le nombre de voix est fixé à la création, donc rien n'est alloué ensuite.
pub struct Mixer {
    slots: Vec<Slot>,
    max_voices: usize,
}

impl Mixer {
    pub fn new(max_voices: usize) -> Self {
        Self { slots: Vec::with_capacity(max_voices), max_voices }
    }

    /// Fait partir une voix dans `delay` échantillons. Rend `false` s'il n'y a plus de place : elle est alors perdue.
    pub fn start(&mut self, voice: Voice, delay: usize) -> bool {
        // Sans cette limite, `push` allouerait une plus grande mémoire.
        let has_room = self.slots.len() < self.max_voices;
        if has_room {
            self.slots.push(Slot { delay, voice });
        }
        has_room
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
            for frame in &mut output[begin..] {
                if slot.voice.is_finished() {
                    break;
                }
                let next = slot.voice.next_frame();
                frame.left += next.left;
                frame.right += next.right;
            }
        }
        self.slots.retain(|slot| slot.delay > 0 || !slot.voice.is_finished());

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
