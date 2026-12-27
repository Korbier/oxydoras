//! La batterie, calculée elle aussi.
//!
//! Un coup est fait de deux ingrédients : une peau, soit un sinus dont la hauteur chute, et un souffle, soit du bruit sans ses graves.

use std::f32::consts::TAU;
use crate::synth::{Filter, FilterKind, Noise};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Drum {
    /// La grosse caisse : le « boum » de chaque temps.
    Kick,
    /// La caisse claire, qui répond à la grosse caisse.
    Snare,
    /// Le charleston fermé : un « ts » très bref.
    ClosedHat,
    /// Le charleston ouvert, qui dure plus longtemps.
    OpenHat,
    /// Des mains qui claquent, presque ensemble.
    Clap,
    /// Un coup sec sur le bord du tambour.
    Rim,
}

/// Le son d'une peau. Les fréquences sont en hertz et les durées en secondes.
struct Skin {
    level: f32,
    /// La hauteur au moment du coup, puis celle où elle se pose.
    from: f32,
    to: f32,
    /// Le temps de passer de l'une à l'autre.
    drop: f32,
    decay: f32,
}

struct Breath {
    level: f32,
    /// Tout ce qui est plus grave est retiré.
    above: f32,
    decay: f32,
    /// Combien de coups très rapprochés, avant le dernier.
    flutter: u32,
}

/// La recette de chaque instrument. C'est ici qu'on change un son : essaie d'autres nombres, et relance l'exemple `3001_first_song`.
const fn recipe(drum: Drum) -> (Option<Skin>, Option<Breath>) {
    match drum {
        Drum::Kick => (Some(Skin { level: 1.0, from: 190.0, to: 48.0, drop: 0.09, decay: 0.38 }), Some(Breath { level: 0.12, above: 1500.0, decay: 0.012, flutter: 0 })),
        Drum::Snare => (Some(Skin { level: 0.5, from: 290.0, to: 180.0, drop: 0.05, decay: 0.14 }), Some(Breath { level: 0.55, above: 1200.0, decay: 0.2, flutter: 0 })),
        Drum::ClosedHat => (None, Some(Breath { level: 0.35, above: 8000.0, decay: 0.06, flutter: 0 })),
        Drum::OpenHat => (None, Some(Breath { level: 0.35, above: 7000.0, decay: 0.4, flutter: 0 })),
        Drum::Clap => (None, Some(Breath { level: 0.7, above: 1000.0, decay: 0.22, flutter: 3 })),
        Drum::Rim => (Some(Skin { level: 0.6, from: 900.0, to: 520.0, drop: 0.01, decay: 0.04 }), Some(Breath { level: 0.2, above: 3000.0, decay: 0.015, flutter: 0 })),
    }
}

/// Un coup en cours.
#[derive(Debug, Clone)]
pub(super) struct DrumHit {
    drum: Drum,
    /// L'endroit de l'onde de la peau, de 0 à 1.
    phase: f32,
    noise: Noise,
    filter: Filter,
    sample_rate: f32,
}

/// L'écart entre deux coups d'un même `flutter`.
const FLUTTER_GAP: f32 = 0.011;

impl DrumHit {
    pub fn new(drum: Drum, sample_rate: f32, seed: u32) -> Self {
        let above = recipe(drum).1.map_or(0.0, |breath| breath.above);
        Self {
            drum,
            phase: 0.0,
            noise: Noise::new(seed),
            filter: Filter::new(FilterKind::HighPass, above, 0.0, sample_rate),
            sample_rate,
        }
    }

    /// La durée d'un coup, en secondes.
    pub fn duration(drum: Drum) -> f32 {
        let (skin, breath) = recipe(drum);
        let skin = skin.map_or(0.0, |skin| skin.decay);
        let breath = breath.map_or(0.0, |breath| breath.decay + breath.flutter as f32 * FLUTTER_GAP);
        skin.max(breath)
    }

    /// `time` est le temps depuis le coup, en secondes.
    pub fn next_sample(&mut self, time: f32) -> f32 {
        let (skin, breath) = recipe(self.drum);
        let mut sample = 0.0;

        if let Some(skin) = skin {
            let frequency = skin.to + (skin.from - skin.to) * fade(time, skin.drop);
            sample += (self.phase * TAU).sin() * skin.level * fade(time, skin.decay);
            self.phase = (self.phase + frequency / self.sample_rate).fract();
        }

        if let Some(breath) = breath {
            // Les premiers coups sont coupés par le suivant, et le dernier s'éteint normalement.
            let index = ((time / FLUTTER_GAP) as u32).min(breath.flutter);
            let since_hit = time - index as f32 * FLUTTER_GAP;
            let decay = if index < breath.flutter { FLUTTER_GAP } else { breath.decay };
            sample += self.filter.process(self.noise.next_sample()) * breath.level * fade(since_hit, decay);
        }

        sample
    }
}

/// De 1 à 0 en `duration` secondes, d'abord vite puis lentement. Vaut exactement 0 à la fin.
fn fade(time: f32, duration: f32) -> f32 {
    let progress = time / duration;
    (-5.0 * progress).exp() * (1.0 - progress).max(0.0)
}
