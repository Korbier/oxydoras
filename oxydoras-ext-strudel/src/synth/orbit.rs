//! Un groupe de notes qui partagent leur écho et leur réverbération.

use crate::note::{Duck, Effects};
use crate::synth::{Delay, Frame, Reverb};

/// La taille des morceaux calculés d'un coup.
pub(super) const BLOCK: usize = 256;

/// Un groupe de notes qui partagent leur écho et leur réverbération : en calculer un par note coûterait trop cher.
pub(super) struct Orbit {
    /// Ce qui s'entend directement, et ce qui part dans chaque effet.
    dry: [Frame; BLOCK],
    to_delay: [Frame; BLOCK],
    to_reverb: [Frame; BLOCK],
    delay: Delay,
    reverb: Reverb,
    dip: Dip,
    /// Des notes ont écrit dans les tableaux ci-dessus.
    used: bool,
}

/// Le volume d'une orbite que d'autres notes font baisser.
struct Dip {
    level: f32,
    /// Le volume au moment du dernier coup, et le plus bas qu'il fera atteindre.
    from: f32,
    floor: f32,
    /// En échantillons : le temps écoulé depuis ce coup, celui de la descente et celui de la remontée.
    elapsed: f32,
    fall: f32,
    rise: f32,
}

impl Dip {
    /// Le temps de baisser, en secondes. Instantané, il s'entendrait comme un clic.
    const FALL: f32 = 0.003;

    fn next_level(&mut self) -> f32 {
        if self.elapsed < self.fall {
            self.level = self.from + (self.floor - self.from) * self.elapsed / self.fall;
        } else if self.elapsed < self.fall + self.rise {
            let progress = (self.elapsed - self.fall) / self.rise;
            // Un `smoothstep` : ni la remontée ni son arrivée ne sont brusques.
            self.level = self.floor + (1.0 - self.floor) * progress * progress * (3.0 - 2.0 * progress);
        } else {
            self.level = 1.0;
        }
        self.elapsed += 1.0;
        self.level
    }
}

impl Orbit {
    pub fn new(sample_rate: u32) -> Self {
        Self {
            dry: [Frame::default(); BLOCK],
            to_delay: [Frame::default(); BLOCK],
            to_reverb: [Frame::default(); BLOCK],
            delay: Delay::new(sample_rate),
            reverb: Reverb::new(sample_rate),
            dip: Dip { level: 1.0, from: 1.0, floor: 1.0, elapsed: f32::MAX, fall: Dip::FALL * sample_rate as f32, rise: 0.0 },
            used: false,
        }
    }

    /// Une note démarre ici. L'écho et la réverbération prennent ses réglages, si elle s'en sert.
    pub fn configure(&mut self, effects: &Effects) {
        if effects.delay > 0.0 {
            self.delay.set(effects.delay_time, effects.delay_feedback);
        }
        if effects.room > 0.0 {
            self.reverb.set_size(effects.room_size);
        }
    }

    pub fn duck(&mut self, duck: &Duck, sample_rate: f32) {
        self.dip = Dip { from: self.dip.level, floor: 1.0 - duck.depth, elapsed: 0.0, rise: duck.attack * sample_rate, ..self.dip };
    }

    /// Ajoute l'échantillon `index` d'une note.
    pub fn add(&mut self, index: usize, frame: Frame, effects: &Effects) {
        self.used = true;
        self.dry[index] += frame;
        if effects.delay > 0.0 {
            self.to_delay[index] += frame * effects.delay;
        }
        if effects.room > 0.0 {
            self.to_reverb[index] += frame * effects.room;
        }
    }

    pub fn is_silent(&self) -> bool {
        self.delay.is_silent() && self.reverb.is_silent()
    }

    /// Ajoute le son de toute l'orbite à `output`, puis se vide.
    pub fn drain(&mut self, output: &mut [Frame]) {
        let has_sound = self.used || !self.is_silent();
        for (index, frame) in output.iter_mut().enumerate() {
            // Le volume avance même dans le silence : il doit être à sa place quand le son revient.
            let level = self.dip.next_level();
            if has_sound {
                let echo = self.delay.process(self.to_delay[index]);
                let room = self.reverb.process(self.to_reverb[index]);
                *frame += (self.dry[index] + echo + room) * level;
            }
        }
        if self.used {
            let length = output.len();
            for buffer in [&mut self.dry, &mut self.to_delay, &mut self.to_reverb] {
                buffer[..length].fill(Frame::default());
            }
            self.used = false;
        }
    }
}
