//! Le calcul du son, échantillon par échantillon.
//!
//! Une [`Voice`] joue une note : un oscillateur ou une batterie, puis les filtres, l'enveloppe et la saturation. Le [`Mixer`] additionne les voix
//! par orbite, et ajoute à chacune son écho et sa réverbération.
//!
//! Rien ici n'alloue de mémoire une fois le `Mixer` créé : ce code tourne dans le thread audio, qui ne peut pas attendre.

use std::ops::{Add, AddAssign, Mul};

mod delay;
mod drum;
mod envelope;
mod filter;
mod mixer;
mod orbit;
mod oscillator;
mod reverb;
mod voice;

pub use delay::{Delay, MAX_DELAY};
pub use drum::Drum;
pub use envelope::Envelope;
pub use filter::{Filter, FilterKind};
pub use mixer::{MAX_ORBITS, MAX_TRACKS, Mixer};
pub use oscillator::{MAX_UNISON, Noise, Oscillator, Supersaw, Waveform};
pub use reverb::Reverb;
pub use voice::Voice;

/// La valeur envoyée à chaque oreille à un instant donné, entre -1 et 1.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Frame {
    pub left: f32,
    pub right: f32,
}

impl Add for Frame {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self { left: self.left + other.left, right: self.right + other.right }
    }
}

impl AddAssign for Frame {
    fn add_assign(&mut self, other: Self) {
        *self = *self + other;
    }
}

impl Mul<f32> for Frame {
    type Output = Self;

    fn mul(self, gain: f32) -> Self {
        Self { left: self.left * gain, right: self.right * gain }
    }
}

impl Frame {
    /// Trop faible pour s'entendre : 100 000 fois moins que le maximum.
    fn is_inaudible(self) -> bool {
        self.left.abs().max(self.right.abs()) < 1e-5
    }
}
