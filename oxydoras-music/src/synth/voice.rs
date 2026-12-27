//! Une note en train de sonner.

use crate::note::{Instrument, Note};
use crate::synth::drum::DrumHit;
use crate::synth::{Envelope, Filter, FilterKind, Frame, Oscillator};

/// Une note en train de sonner, de l'oscillateur jusqu'aux deux oreilles.
#[derive(Debug, Clone)]
pub struct Voice {
    source: Source,
    low_pass: Option<Filter>,
    high_pass: Option<Filter>,
    left_gain: f32,
    right_gain: f32,
    /// Le nombre d'échantillons déjà joués. Un entier : additionner des secondes en `f32` finirait par dériver.
    position: u32,
    sample_rate: f32,
}

// Une voix vit dans un tableau déjà réservé : une `Box` obligerait le thread audio à allouer.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone)]
enum Source {
    Wave(Oscillator, Envelope),
    Drum(DrumHit, f32),
}

/// Le volume d'une note tenue. Plus bas que la batterie : elle dure, et plusieurs sonnent souvent ensemble.
const WAVE_LEVEL: f32 = 0.35;
const DRUM_LEVEL: f32 = 0.8;

impl Voice {
    /// `duration` est la durée de la note en secondes, sans son extinction. `seed` donne un bruit différent à chaque coup.
    pub fn new(note: &Note, duration: f32, sample_rate: f32, seed: u32) -> Self {
        let (source, level) = match note.instrument {
            Instrument::Wave(waveform) => {
                let envelope = Envelope::new(note.attack, note.decay, note.sustain, note.release, duration);
                (Source::Wave(Oscillator::new(waveform, note.frequency(), sample_rate, seed), envelope), WAVE_LEVEL)
            }
            Instrument::Drum(drum) => (Source::Drum(DrumHit::new(drum, sample_rate, seed), DrumHit::duration(drum)), DRUM_LEVEL),
        };

        // Le sinus et le cosinus gardent la même puissance partout. Avec un simple partage, le son faiblirait au milieu.
        let angle = note.pan * std::f32::consts::FRAC_PI_2;
        let gain = note.gain * level;
        Self {
            source,
            low_pass: note.low_pass.map(|frequency| Filter::new(FilterKind::LowPass, frequency, note.low_pass_resonance, sample_rate)),
            high_pass: note.high_pass.map(|frequency| Filter::new(FilterKind::HighPass, frequency, 0.0, sample_rate)),
            left_gain: gain * angle.cos(),
            right_gain: gain * angle.sin(),
            position: 0,
            sample_rate,
        }
    }

    pub fn is_finished(&self) -> bool {
        match &self.source {
            Source::Wave(_, envelope) => envelope.is_finished(self.time()),
            Source::Drum(_, duration) => self.time() >= *duration,
        }
    }

    pub fn next_frame(&mut self) -> Frame {
        let time = self.time();
        // L'enveloppe passe après les filtres : un filtre très résonant continue de vibrer seul, et doit s'éteindre avec la note.
        let (mut sample, level) = match &mut self.source {
            Source::Wave(oscillator, envelope) => (oscillator.next_sample(), envelope.level(time)),
            Source::Drum(hit, duration) => (hit.next_sample(time), ((*duration - time) / 0.002).clamp(0.0, 1.0)),
        };
        for filter in [&mut self.low_pass, &mut self.high_pass].into_iter().flatten() {
            sample = filter.process(sample);
        }
        self.position += 1;

        sample *= level;
        Frame { left: sample * self.left_gain, right: sample * self.right_gain }
    }

    fn time(&self) -> f32 {
        self.position as f32 / self.sample_rate
    }
}
