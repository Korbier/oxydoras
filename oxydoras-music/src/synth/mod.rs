//! Le calcul du son, échantillon par échantillon.
//!
//! Une [`Voice`] joue une note : un oscillateur ou une batterie, puis les filtres, puis l'enveloppe. Le [`Mixer`] additionne les voix.
//!
//! Rien ici n'alloue de mémoire une fois le `Mixer` créé : ce code tourne dans le thread audio, qui ne peut pas attendre.

mod drum;
mod envelope;
mod filter;
mod mixer;
mod oscillator;
mod voice;

pub use drum::Drum;
pub use envelope::Envelope;
pub use filter::{Filter, FilterKind};
pub use mixer::{MAX_TRACKS, Mixer};
pub use oscillator::{Noise, Oscillator, Waveform};
pub use voice::Voice;

/// La valeur envoyée à chaque oreille à un instant donné, entre -1 et 1.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Frame {
    pub left: f32,
    pub right: f32,
}
