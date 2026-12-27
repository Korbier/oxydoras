//! Les ondes de base.

use crate::note::Unison;
use crate::synth::Frame;

/// La forme d'une onde. Plus elle est anguleuse, plus le son est riche en aigus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Waveform {
    /// Une seule fréquence : un son pur, comme un sifflement.
    Sine,
    /// Doux, proche d'une flûte.
    Triangle,
    /// Creux, comme une vieille console de jeu.
    Square,
    /// Le plus riche : la base de beaucoup de sons électro, une fois filtré.
    Sawtooth,
    /// Aucune hauteur : un souffle, comme une radio mal réglée.
    WhiteNoise,
}

/// Une onde qui se répète, à la fréquence choisie.
#[derive(Debug, Clone)]
pub struct Oscillator {
    waveform: Waveform,
    /// L'endroit de l'onde où on se trouve, de 0 à 1. Comme un `fract(uv.x * n)` dans un shader.
    phase: f32,
    /// Ce qu'il faut avancer à chaque échantillon.
    step: f32,
    noise: Noise,
}

impl Oscillator {
    /// `seed` ne sert qu'au bruit : deux notes avec la même donnent le même.
    pub fn new(waveform: Waveform, frequency: f32, sample_rate: f32, seed: u32) -> Self {
        let mut oscillator = Self { waveform, phase: 0.0, step: 0.0, noise: Noise::new(seed) };
        oscillator.set_frequency(frequency, sample_rate);
        oscillator
    }

    /// Change la hauteur sans saut dans l'onde.
    pub fn set_frequency(&mut self, frequency: f32, sample_rate: f32) {
        // Au-delà de la moitié de la fréquence d'échantillonnage, une onde ne peut plus être représentée : elle s'entendrait comme une autre note.
        self.step = (frequency / sample_rate).clamp(0.0, 0.5);
    }

    pub fn next_sample(&mut self) -> f32 {
        let phase = self.phase;
        self.phase = (phase + self.step).fract();

        match self.waveform {
            Waveform::Sine => (phase * std::f32::consts::TAU).sin(),
            // Décalé d'un quart, pour partir de 0 comme le sinus.
            Waveform::Triangle => 1.0 - 4.0 * ((phase + 0.75).fract() - 0.5).abs(),
            Waveform::Square => {
                let edges = smooth_edge(phase, self.step) - smooth_edge((phase + 0.5).fract(), self.step);
                if phase < 0.5 { 1.0 + edges } else { -1.0 + edges }
            }
            Waveform::Sawtooth => 2.0 * phase - 1.0 - smooth_edge(phase, self.step),
            Waveform::WhiteNoise => self.noise.next_sample(),
        }
    }
}

/// Le plus grand nombre d'ondes d'un [`Supersaw`].
pub const MAX_UNISON: usize = 9;

/// Plusieurs dents de scie presque à la même hauteur. Elles se rapprochent et s'éloignent sans cesse : c'est ce mouvement qui rend le son épais.
#[derive(Debug, Clone)]
pub struct Supersaw {
    saws: [Saw; MAX_UNISON],
    count: usize,
}

#[derive(Debug, Clone, Copy, Default)]
struct Saw {
    phase: f32,
    step: f32,
    left: f32,
    right: f32,
}

impl Supersaw {
    /// Chaque onde part d'un endroit au hasard, choisi par `seed` : parties ensemble, elles feraient un clic.
    pub fn new(unison: Unison, frequency: f32, sample_rate: f32, seed: u32) -> Self {
        let count = unison.voices.clamp(1, MAX_UNISON);
        let mut random = Noise::new(seed);
        let mut saws = [Saw::default(); MAX_UNISON];

        for (index, saw) in saws.iter_mut().take(count).enumerate() {
            // De -1 pour la plus grave à 1 pour la plus aiguë.
            let place = if count == 1 { 0.0 } else { 2.0 * index as f32 / (count - 1) as f32 - 1.0 };
            // Une à gauche, une à droite : rangées par hauteur, les graves seraient toutes du même côté.
            let side = if index % 2 == 0 { place } else { -place } * unison.spread;
            let frequency = frequency * 2.0f32.powf(place * unison.detune / 2.0 / 12.0);
            // Des ondes sans lien entre elles s'ajoutent en puissance, d'où la racine.
            let gain = |side: f32| ((1.0 + side) / count as f32).sqrt();
            *saw = Saw {
                phase: (random.next_sample() * 0.5 + 0.5).fract(),
                step: (frequency / sample_rate).clamp(0.0, 0.5),
                left: gain(-side),
                right: gain(side),
            };
        }
        Self { saws, count }
    }

    pub fn next_frame(&mut self) -> Frame {
        let mut frame = Frame::default();
        for saw in &mut self.saws[..self.count] {
            let sample = 2.0 * saw.phase - 1.0 - smooth_edge(saw.phase, saw.step);
            saw.phase = (saw.phase + saw.step).fract();
            frame.left += sample * saw.left;
            frame.right += sample * saw.right;
        }
        frame
    }
}

/// L'anti-aliasing du son, nommé PolyBLEP. Donne ce qu'il faut ajouter autour d'un saut de l'onde, placé à la phase 0, pour l'étaler sur deux
/// échantillons. Loin du saut, il n'y a rien à corriger.
///
/// Sans cela, un saut tombe toujours sur un échantillon entier, donc un peu trop tôt ou trop tard : on entend de fausses notes dans les aigus.
fn smooth_edge(phase: f32, step: f32) -> f32 {
    if phase < step {
        let distance = phase / step;
        distance + distance - distance * distance - 1.0
    } else if phase > 1.0 - step {
        let distance = (phase - 1.0) / step;
        distance * distance + distance + distance + 1.0
    } else {
        0.0
    }
}

/// Un bruit blanc : des valeurs au hasard entre -1 et 1. Le générateur est Xorshift, très rapide.
#[derive(Debug, Clone)]
pub struct Noise {
    state: u32,
}

impl Noise {
    pub fn new(seed: u32) -> Self {
        // L'état ne doit jamais valoir 0, dont Xorshift ne sort pas. La multiplication éloigne deux graines voisines.
        Self { state: seed.wrapping_mul(0x9E37_79B1) | 1 }
    }

    pub fn next_sample(&mut self) -> f32 {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 17;
        self.state ^= self.state << 5;
        self.state as f32 / u32::MAX as f32 * 2.0 - 1.0
    }
}
