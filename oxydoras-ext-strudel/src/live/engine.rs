//! Ce qui tourne dans le thread de la carte son.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use rtrb::Consumer;
use crate::live::Controls;
use crate::synth::{Frame, MAX_TRACKS, Mixer, Voice};

/// Un ordre du séquenceur. Sans aucun pointeur : le thread audio n'a rien à libérer.
#[allow(clippy::large_enum_variant)]
pub(super) enum Command {
    /// `sample` est compté depuis le début du son.
    Start { voice: Voice, track: usize, sample: u64 },
    /// La piste a disparu du morceau.
    Stop { track: usize },
}

/// Calcule le son du morceau en cours. Rien ici n'alloue, n'attend ou n'écrit de message : la carte son n'attend pas.
pub struct Engine {
    commands: Consumer<Command>,
    mixer: Mixer,
    controls: Controls,
    /// Ce qui est déjà calculé, en échantillons.
    position: u64,
    /// La même valeur, pour le séquenceur.
    played: Arc<AtomicU64>,
}

impl Engine {
    pub(super) fn new(commands: Consumer<Command>, controls: Controls, played: Arc<AtomicU64>, sample_rate: u32) -> Self {
        /// Même un morceau chargé fait rarement sonner plus de quelques dizaines de notes à la fois. Au-delà, les suivantes sont perdues.
        const MAX_VOICES: usize = 256;
        let mut engine = Self { commands, mixer: Mixer::new(MAX_VOICES, sample_rate), controls, position: 0, played };
        engine.read_tracks();
        engine.mixer.skip_fades();
        engine
    }

    /// Remplit `output` avec la suite du son.
    pub fn fill(&mut self, output: &mut [Frame]) {
        while let Ok(command) = self.commands.pop() {
            match command {
                // Une note en retard part tout de suite.
                Command::Start { voice, track, sample } => _ = self.mixer.start(voice, track, sample.saturating_sub(self.position) as usize),
                Command::Stop { track } => self.mixer.stop(track),
            }
        }
        self.read_tracks();
        if self.controls.is_finishing() {
            self.mixer.fade_out();
        }
        self.mixer.fill(output);

        self.position += output.len() as u64;
        self.played.store(self.position, Ordering::Relaxed);
    }

    fn read_tracks(&mut self) {
        for track in 0..MAX_TRACKS {
            self.mixer.set_audible(track, self.controls.is_audible(track));
        }
    }
}
