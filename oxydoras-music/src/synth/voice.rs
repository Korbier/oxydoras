//! Une note en train de sonner.

use crate::note::{Duck, Effects, Instrument, Note, Sweep};
use crate::synth::drum::DrumHit;
use crate::synth::{Envelope, Filter, FilterKind, Frame, Oscillator, Supersaw};

/// Une note en train de sonner, de l'oscillateur jusqu'aux deux oreilles.
#[derive(Debug, Clone)]
pub struct Voice {
    source: Source,
    low_pass: Option<LowPass>,
    high_pass: Option<[Filter; 2]>,
    left_gain: f32,
    right_gain: f32,
    volume: f32,
    effects: Effects,
    duck: Duck,
    /// Le nombre d'échantillons déjà joués. Un entier : additionner des secondes en `f32` finirait par dériver.
    position: u32,
    sample_rate: f32,
}

// Une voix vit dans un tableau déjà réservé : une `Box` obligerait le thread audio à allouer.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone)]
enum Source {
    Wave(Oscillator, Envelope),
    Supersaw(Supersaw, Envelope),
    Drum(DrumHit, f32),
}

/// Un filtre par oreille, car un [`Supersaw`] y envoie deux sons différents.
#[derive(Debug, Clone)]
struct LowPass {
    first: [Filter; 2],
    /// Un second passage double la pente.
    second: Option<[Filter; 2]>,
    frequency: f32,
    /// Le mouvement du filtre, et sa hauteur en octaves.
    sweep: Option<(Envelope, f32)>,
}

/// Le volume d'une note tenue. Plus bas que la batterie : elle dure, et plusieurs sonnent souvent ensemble.
const WAVE_LEVEL: f32 = 0.35;
const DRUM_LEVEL: f32 = 0.8;

impl Voice {
    /// `duration` est la durée de la note en secondes, sans son extinction. `seed` donne un bruit différent à chaque coup.
    pub fn new(note: &Note, duration: f32, sample_rate: f32, seed: u32) -> Self {
        let envelope = || Envelope::new(note.attack, note.decay, note.sustain, note.release, duration);
        let (source, level) = match note.instrument {
            Instrument::Wave(waveform) => (Source::Wave(Oscillator::new(waveform, note.frequency(), sample_rate, seed), envelope()), WAVE_LEVEL),
            Instrument::Supersaw => (Source::Supersaw(Supersaw::new(note.unison, note.frequency(), sample_rate, seed), envelope()), WAVE_LEVEL),
            Instrument::Drum(drum) => (Source::Drum(DrumHit::new(drum, sample_rate, seed), DrumHit::duration(drum)), DRUM_LEVEL),
        };

        // Le sinus et le cosinus gardent la même puissance partout. Avec un simple partage, le son faiblirait au milieu.
        let angle = note.pan * std::f32::consts::FRAC_PI_2;
        Self {
            source,
            low_pass: note.low_pass.map(|frequency| LowPass::new(frequency, note.low_pass_resonance, note.low_pass_steep, &note.low_pass_sweep, duration, sample_rate)),
            high_pass: note.high_pass.map(|frequency| pair(Filter::new(FilterKind::HighPass, frequency, 0.0, sample_rate))),
            left_gain: angle.cos(),
            right_gain: angle.sin(),
            volume: note.gain * level,
            effects: note.effects,
            duck: note.duck,
            position: 0,
            sample_rate,
        }
    }

    pub fn is_finished(&self) -> bool {
        match &self.source {
            Source::Wave(_, envelope) | Source::Supersaw(_, envelope) => envelope.is_finished(self.time()),
            Source::Drum(_, duration) => self.time() >= *duration,
        }
    }

    pub fn effects(&self) -> &Effects {
        &self.effects
    }

    pub fn duck(&self) -> &Duck {
        &self.duck
    }

    pub fn next_frame(&mut self) -> Frame {
        let time = self.time();
        let mono = |sample| Frame { left: sample, right: sample };
        // L'enveloppe passe après les filtres : un filtre très résonant continue de vibrer seul, et doit s'éteindre avec la note.
        let (mut frame, level) = match &mut self.source {
            Source::Wave(oscillator, envelope) => (mono(oscillator.next_sample()), envelope.level(time)),
            Source::Supersaw(saws, envelope) => (saws.next_frame(), envelope.level(time)),
            Source::Drum(hit, duration) => (mono(hit.next_sample(time)), ((*duration - time) / 0.002).clamp(0.0, 1.0)),
        };
        if let Some(low_pass) = &mut self.low_pass {
            frame = low_pass.process(frame, self.position, time);
        }
        if let Some(high_pass) = &mut self.high_pass {
            frame = filter(high_pass, frame);
        }
        self.position += 1;

        frame = frame * level;
        if self.effects.distort > 0.0 {
            let volume = self.effects.distort_volume;
            frame = Frame { left: distort(frame.left, self.effects.distort), right: distort(frame.right, self.effects.distort) } * volume;
        }
        Frame { left: frame.left * self.left_gain, right: frame.right * self.right_gain } * self.volume
    }

    fn time(&self) -> f32 {
        self.position as f32 / self.sample_rate
    }
}

impl LowPass {
    fn new(frequency: f32, resonance: f32, steep: bool, sweep: &Sweep, duration: f32, sample_rate: f32) -> Self {
        // Deux passages identiques creuseraient le son autour de la limite. Ces deux corrections, en décibels, sont celles d'un filtre de
        // Butterworth : aucun creux.
        let (first, second) = if steep { (resonance + 5.33, Some(-2.32)) } else { (resonance, None) };
        Self {
            first: pair(Filter::new(FilterKind::LowPass, frequency, first, sample_rate)),
            second: second.map(|resonance| pair(Filter::new(FilterKind::LowPass, frequency, resonance, sample_rate))),
            frequency,
            sweep: (sweep.octaves != 0.0).then(|| (Envelope::new(sweep.attack, sweep.decay, sweep.sustain, sweep.release, duration), sweep.octaves)),
        }
    }

    fn process(&mut self, frame: Frame, position: u32, time: f32) -> Frame {
        /// Déplacer le filtre coûte cher, et l'oreille n'entend pas des pas d'un tiers de milliseconde.
        const PERIOD: u32 = 16;
        if let Some((envelope, octaves)) = &self.sweep
            && position.is_multiple_of(PERIOD)
        {
            let frequency = self.frequency * 2.0f32.powf(envelope.level(time) * octaves);
            for filter in self.first.iter_mut().chain(self.second.iter_mut().flatten()) {
                filter.set_frequency(frequency);
            }
        }

        let frame = filter(&mut self.first, frame);
        match &mut self.second {
            Some(second) => filter(second, frame),
            None => frame,
        }
    }
}

fn pair(filter: Filter) -> [Filter; 2] {
    [filter.clone(), filter]
}

fn filter([left, right]: &mut [Filter; 2], frame: Frame) -> Frame {
    Frame { left: left.process(frame.left), right: right.process(frame.right) }
}

/// Amplifie, puis écrase ce qui dépasse. `tanh` est presque droite près de 0 et plate au loin : les sons faibles montent, les forts plafonnent.
///
/// Un son au maximum y reste, quel que soit `amount`.
fn distort(sample: f32, amount: f32) -> f32 {
    let drive = (amount * 0.5).exp();
    (sample * drive).tanh() / drive.tanh()
}
