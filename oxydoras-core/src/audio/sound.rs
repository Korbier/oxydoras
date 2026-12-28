use std::path::Path;
use std::sync::Arc;
use oxydoras_ext_strudel::Song;
use oxydoras_ext_strudel::synth::Frame;
use crate::error::CoreError;

/// La fréquence à laquelle les bruitages sont calculés. Le mélangeur s'adapte à celle de la carte son.
pub(super) const SAMPLE_RATE: u32 = 48_000;

/// Un bruitage prêt à jouer : le choc d'une balle, une porte. Vient de [`Audio::load_sound`](crate::audio::Audio::load_sound).
///
/// Tout le son est calculé au chargement, puis gardé en mémoire. Le jouer ne fait que le relire, donc il part sans attendre, et plusieurs fois à la
/// fois s'il le faut. Le cloner ne copie pas le son.
#[derive(Clone)]
pub struct Sound {
    frames: Arc<[Frame]>,
}

impl Sound {
    /// Calcule le premier cycle du fichier, et la fin de ses dernières notes.
    pub(super) fn load(path: &Path) -> Result<Self, CoreError> {
        Ok(Self::new(Song::load(path)?.render(1, SAMPLE_RATE)))
    }

    /// Le silence de la fin est retiré : il occuperait une voix pour rien.
    pub(super) fn new(mut frames: Vec<Frame>) -> Self {
        /// Dix mille fois moins que le maximum.
        const SILENCE: f32 = 1e-4;
        let length = frames.iter().rposition(|frame| frame.left.abs().max(frame.right.abs()) > SILENCE).map_or(0, |last| last + 1);
        frames.truncate(length);
        Self { frames: frames.into() }
    }

    #[cfg(test)]
    pub(super) fn frames(&self) -> &Arc<[Frame]> {
        &self.frames
    }

    /// La durée, en secondes, à sa hauteur d'origine.
    pub fn duration(&self) -> f32 {
        self.frames.len() as f32 / SAMPLE_RATE as f32
    }
}

/// La façon de jouer un [`Sound`], pour qu'il ne soit pas toujours le même.
///
/// ```
/// use oxydoras_core::audio::Playback;
///
/// let higher = Playback { pitch: 1.2, ..Default::default() };
/// # assert_eq!(higher.volume, 1.0);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Playback {
    /// De 0 à 1.
    pub volume: f32,
    /// Multiplie la hauteur, de 1/4 à 4 : à 2, le son est une octave plus haut. Il est lu plus vite, donc il dure aussi deux fois moins.
    pub pitch: f32,
}

impl Default for Playback {
    fn default() -> Self {
        Self { volume: 1.0, pitch: 1.0 }
    }
}

/// Une lecture d'un [`Sound`], dans le thread audio.
pub(super) struct SoundVoice {
    sound: Sound,
    volume: f32,
    /// Où en est la lecture. Entre deux valeurs du tableau, le plus souvent.
    position: f64,
    step: f64,
}

impl SoundVoice {
    /// `sample_rate` est celle de la carte son. Une valeur hors limites est ramenée à la limite, et `NaN` à la valeur par défaut.
    pub fn new(sound: Sound, playback: Playback, sample_rate: u32) -> Self {
        let or_one = |value: f32| if value.is_nan() { 1.0 } else { value };
        let pitch = f64::from(or_one(playback.pitch).clamp(0.25, 4.0));
        Self {
            sound,
            volume: or_one(playback.volume).clamp(0.0, 1.0),
            position: 0.0,
            step: pitch * f64::from(SAMPLE_RATE) / f64::from(sample_rate),
        }
    }

    pub fn is_finished(&self) -> bool {
        self.position >= self.sound.frames.len() as f64
    }

    /// Ajoute la suite du son à `output`.
    pub fn add_to(&mut self, output: &mut [Frame]) {
        let frames = &self.sound.frames;
        for output in output {
            let index = self.position as usize;
            let Some(&current) = frames.get(index) else { return };
            // Entre deux valeurs, on suit la droite qui les relie. Après la dernière, c'est le silence.
            let next = frames.get(index + 1).copied().unwrap_or_default();
            let part = self.position.fract() as f32;
            *output += (current * (1.0 - part) + next * part) * self.volume;
            self.position += self.step;
        }
    }
}
