use std::sync::Arc;
use oxydoras_ext_strudel::Param;
use oxydoras_ext_strudel::live::{Controls, TrackState};
use crate::audio::mixer::Fader;

/// Un morceau en train de se jouer, que le jeu fait évoluer. Vient de [`Audio::play_music`](crate::audio::Audio::play_music).
///
/// La détruire éteint le morceau, en une demi-seconde. Pour passer à un autre, il suffit donc de la remplacer : les deux se croisent.
///
/// ```no_run
/// # use oxydoras_core::audio::Audio;
/// # let audio = Audio::new();
/// let mut music = audio.play_music("music/menu.strudel")?;
/// // ... la partie commence
/// music = audio.play_music("music/breakout.strudel")?;
/// # drop(music);
/// # Ok::<(), oxydoras_core::error::CoreError>(())
/// ```
#[must_use = "la musique s'arrête quand cet objet est détruit"]
pub struct Music {
    controls: Controls,
    fader: Arc<Fader>,
}

impl Music {
    pub(super) fn new(controls: Controls, fader: Arc<Fader>) -> Self {
        Self { controls, fader }
    }

    /// Coupe une piste avec `false`, ou la rend avec `true`. Un nom inconnu est signalé une fois dans les messages, sans autre effet.
    pub fn set_track(&self, name: &str, audible: bool) {
        self.controls.set_track(name, audible);
    }

    /// Change un paramètre, comme l'uniform d'un shader. Les notes suivantes l'entendent, environ 100 ms plus tard. Une valeur hors limites est
    /// ramenée à la limite. Un nom inconnu est signalé une fois dans les messages, sans autre effet.
    pub fn set_param(&self, name: &str, value: f32) {
        self.controls.set_param(name, value);
    }

    pub fn tracks(&self) -> Vec<TrackState> {
        self.controls.tracks()
    }

    /// Pour les afficher. À redemander après une relecture du fichier, qui en crée de nouveaux.
    pub fn params(&self) -> Vec<Param> {
        self.controls.params()
    }

    /// Le volume de ce morceau, de 0 à 1.
    pub fn set_volume(&self, volume: f32) {
        self.fader.set_volume(volume);
    }
}

impl Drop for Music {
    fn drop(&mut self) {
        self.fader.stop();
    }
}
