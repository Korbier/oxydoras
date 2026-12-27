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
        // Les limites évitent un filtre bloqué sur 0, ou instable tout près de la moitié de la fréquence d'échantillonnage.
        let frequency = frequency.clamp(10.0, sample_rate * 0.45);
        let quality = FRAC_1_SQRT_2 * 10.0f32.powf(resonance / 20.0);

        let gain = (PI * frequency / sample_rate).tan();
        let damping = 1.0 / quality;
        let a1 = 1.0 / (1.0 + gain * (gain + damping));
        let a2 = gain * a1;
        Self { kind, damping, a1, a2, a3: gain * a2, memory: [0.0; 2] }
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
