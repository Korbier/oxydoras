//! L'écho.

use crate::synth::Frame;

/// Le plus long écho possible, en secondes. La mémoire est réservée d'avance.
pub const MAX_DELAY: f32 = 2.0;

/// Un écho : le son revient après un certain temps, puis encore, de plus en plus faible.
pub struct Delay {
    /// Le son des dernières secondes. C'est un anneau : le plus ancien est remplacé par le nouveau.
    memory: Vec<Frame>,
    position: usize,
    /// La distance entre l'écriture et la lecture, en échantillons.
    distance: f32,
    target: f32,
    feedback: f32,
    /// Ce que le filtre de la boucle retient. Chaque écho perd un peu d'aigus, comme dans la nature : il se distingue ainsi du son d'origine.
    smoothed: Frame,
    softness: f32,
    /// Depuis combien d'échantillons rien ne s'entend.
    quiet: usize,
    sample_rate: f32,
}

impl Delay {
    pub fn new(sample_rate: u32) -> Self {
        let length = (MAX_DELAY * sample_rate as f32) as usize + 2;
        let sample_rate = sample_rate as f32;
        Self {
            memory: vec![Frame::default(); length],
            position: 0,
            distance: 1.0,
            target: 1.0,
            feedback: 0.0,
            smoothed: Frame::default(),
            softness: 1.0 - (-std::f32::consts::TAU * 5000.0 / sample_rate).exp(),
            quiet: length,
            sample_rate,
        }
    }

    /// `time` est en secondes. Pendant qu'un écho sonne, le changement est progressif : un saut ferait un clic.
    pub fn set(&mut self, time: f32, feedback: f32) {
        self.target = (time * self.sample_rate).round().clamp(1.0, (self.memory.len() - 2) as f32);
        self.feedback = feedback;
        if self.is_silent() {
            self.distance = self.target;
        }
    }

    /// Rien dans la mémoire ne s'entend plus.
    pub fn is_silent(&self) -> bool {
        self.quiet >= self.memory.len()
    }

    /// Rend l'écho seul, sans le son d'origine.
    pub fn process(&mut self, input: Frame) -> Frame {
        if self.is_silent() && input == Frame::default() {
            return Frame::default();
        }

        self.distance += (self.target - self.distance) * 0.0005;
        if (self.target - self.distance).abs() < 0.01 {
            self.distance = self.target;
        }
        // La distance tombe entre deux échantillons pendant qu'elle change : on mélange les deux, comme un filtrage bilinéaire.
        let (whole, part) = (self.distance as usize, self.distance.fract());
        let length = self.memory.len();
        let at = |distance: usize| self.memory[(self.position + length - distance) % length];
        let output = at(whole) * (1.0 - part) + at(whole + 1) * part;

        self.smoothed += (output + self.smoothed * -1.0) * self.softness;
        let kept = input + self.smoothed * self.feedback;
        self.memory[self.position] = kept;
        self.position = (self.position + 1) % length;
        self.quiet = if kept.is_inaudible() { self.quiet.saturating_add(1) } else { 0 };
        output
    }
}
