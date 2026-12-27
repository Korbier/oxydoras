//! Les filtres, qui retirent une partie des fréquences.

use std::f32::consts::{FRAC_1_SQRT_2, PI};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterKind {
    /// Garde les graves.
    LowPass,
    /// Garde les aigus.
    HighPass,
}

/// Un filtre de 12 décibels par octave : au-delà de la limite, chaque doublement de la fréquence divise le son par quatre.
///
/// C'est un « filtre à variables d'état », dans la forme publiée par Andrew Simper (Cytomic). Il reste stable même quand on change sa fréquence
/// à chaque échantillon.
#[derive(Debug, Clone)]
pub struct Filter {
    kind: FilterKind,
    sample_rate: f32,
    damping: f32,
    a1: f32,
    a2: f32,
    a3: f32,
    /// Ce que le filtre retient du passé. C'est ce qui le distingue d'un shader : il ne peut pas être une fonction du temps seul.
    memory: [f32; 2],
}

impl Filter {
    /// `resonance` est en décibels : ce qu'on ajoute autour de `frequency`. À 0, rien ne ressort.
    pub fn new(kind: FilterKind, frequency: f32, resonance: f32, sample_rate: f32) -> Self {
        let quality = FRAC_1_SQRT_2 * 10.0f32.powf(resonance / 20.0);
        let mut filter = Self { kind, sample_rate, damping: 1.0 / quality, a1: 0.0, a2: 0.0, a3: 0.0, memory: [0.0; 2] };
        filter.set_frequency(frequency);
        filter
    }

    /// Change la limite sans saut dans le son.
    pub fn set_frequency(&mut self, frequency: f32) {
        // Les limites évitent un filtre bloqué sur 0, ou instable tout près de la moitié de la fréquence d'échantillonnage.
        let frequency = frequency.clamp(10.0, self.sample_rate * 0.45);
        let gain = (PI * frequency / self.sample_rate).tan();
        self.a1 = 1.0 / (1.0 + gain * (gain + self.damping));
        self.a2 = gain * self.a1;
        self.a3 = gain * self.a2;
    }

    pub fn process(&mut self, input: f32) -> f32 {
        let [memory1, memory2] = self.memory;
        let difference = input - memory2;
        let band = self.a1 * memory1 + self.a2 * difference;
        let low = memory2 + self.a2 * memory1 + self.a3 * difference;
        self.memory = [2.0 * band - memory1, 2.0 * low - memory2];

        match self.kind {
            FilterKind::LowPass => low,
            FilterKind::HighPass => input - self.damping * band - low,
        }
    }
}
