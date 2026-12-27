//! Ce que le jeu change pendant la lecture.

use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use crate::param::Param;
use crate::synth::MAX_TRACKS;

/// Les pistes et les paramètres du morceau en cours, par leur nom. Une copie agit sur le même morceau.
#[derive(Debug, Clone)]
pub struct Controls {
    shared: Arc<Shared>,
}

#[derive(Debug)]
struct Shared {
    /// Une case par piste, lue par le thread audio : couper une piste ne passe donc pas par la file des notes, et agit tout de suite.
    audible: [AtomicBool; MAX_TRACKS],
    finishing: AtomicBool,
    /// Pris par le jeu et le séquenceur, jamais par le thread audio, et jamais longtemps.
    names: Mutex<Names>,
}

/// Les noms du morceau en cours. Ils changent quand le fichier est relu.
#[derive(Debug, Default)]
pub(super) struct Names {
    pub tracks: Vec<TrackSlot>,
    pub params: Vec<Param>,
    /// Les noms inconnus déjà signalés. Le jeu répète souvent la même demande à chaque frame.
    pub reported: HashSet<String>,
}

/// Une piste, et sa case dans le thread audio.
#[derive(Debug, Clone)]
pub(super) struct TrackSlot {
    pub name: String,
    pub slot: usize,
    /// Ce que dit le fichier, sans tenir compte de ce que le jeu a changé depuis.
    pub muted_in_file: bool,
}

/// Une piste du morceau en cours.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackState {
    pub name: String,
    pub audible: bool,
}

impl Controls {
    pub(super) fn new() -> Self {
        Self {
            shared: Arc::new(Shared {
                audible: [const { AtomicBool::new(true) }; MAX_TRACKS],
                finishing: AtomicBool::new(false),
                names: Mutex::default(),
            }),
        }
    }

    /// Coupe une piste avec `false`, ou la rend avec `true`. Un nom inconnu est signalé une fois dans les messages, sans autre effet.
    pub fn set_track(&self, name: &str, audible: bool) {
        let mut names = self.names();
        match names.tracks.iter().find(|track| track.name == name) {
            Some(track) => self.set_audible(track.slot, audible),
            None => names.report("piste", name, |names| names.tracks.iter().map(|track| track.name.clone()).collect()),
        }
    }

    /// Change un paramètre, comme l'uniform d'un shader. Les notes suivantes l'entendent, environ 100 ms plus tard. Une valeur hors limites est
    /// ramenée à la limite. Un nom inconnu est signalé une fois dans les messages, sans autre effet.
    pub fn set_param(&self, name: &str, value: f32) {
        let mut names = self.names();
        match names.params.iter().find(|param| param.name() == name) {
            Some(param) => param.set(value),
            None => names.report("paramètre", name, |names| names.params.iter().map(|param| param.name().into()).collect()),
        }
    }

    pub fn tracks(&self) -> Vec<TrackState> {
        self.names().tracks.iter().map(|track| TrackState { name: track.name.clone(), audible: self.is_audible(track.slot) }).collect()
    }

    /// Pour les afficher. À redemander après une relecture du fichier, qui en crée de nouveaux.
    pub fn params(&self) -> Vec<Param> {
        self.names().params.clone()
    }

    /// Demande au thread audio de tout éteindre, avant de fermer la sortie son.
    pub(super) fn finish(&self) {
        self.shared.finishing.store(true, Ordering::Relaxed);
    }

    pub(super) fn is_finishing(&self) -> bool {
        self.shared.finishing.load(Ordering::Relaxed)
    }

    /// Le verrou n'est jamais tenu pendant un calcul qui pourrait paniquer, et les noms restent bons dans tous les cas.
    pub(super) fn names(&self) -> MutexGuard<'_, Names> {
        self.shared.names.lock().unwrap_or_else(PoisonError::into_inner)
    }

    // `Relaxed` : chaque case est seule, elle n'annonce aucune autre donnée à lire ensuite.
    pub(super) fn set_audible(&self, slot: usize, audible: bool) {
        self.shared.audible[slot].store(audible, Ordering::Relaxed);
    }

    pub(super) fn is_audible(&self, slot: usize) -> bool {
        self.shared.audible[slot].load(Ordering::Relaxed)
    }
}

impl Names {
    fn report(&mut self, kind: &str, name: &str, known: impl Fn(&Self) -> Vec<String>) {
        if self.reported.insert(name.into()) {
            let known = known(self);
            let known = if known.is_empty() { "aucun".into() } else { known.join(", ") };
            tracing::warn!("le morceau n'a pas de {kind} `{name}`. Noms connus : {known}");
        }
    }
}
