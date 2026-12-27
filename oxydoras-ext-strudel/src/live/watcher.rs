//! La relecture du fichier quand il change.

use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime};
use crate::error::LoadError;
use crate::song::Song;

const PERIOD: Duration = Duration::from_millis(100);

/// Surveille un morceau. Demander sa date au système dix fois par seconde ne coûte presque rien, et évite une dépendance.
pub(super) struct Watcher {
    path: PathBuf,
    loaded: Option<Stamp>,
    /// Un changement déjà vu une fois.
    pending: Option<Option<Stamp>>,
    next_check: Instant,
}

/// Ce qui change quand le fichier est enregistré : sa date et sa taille.
type Stamp = (SystemTime, u64);

impl Watcher {
    pub fn open(path: PathBuf) -> Result<(Self, Song), LoadError> {
        // Avant de lire : un changement pendant la lecture sera vu ensuite.
        let loaded = stamp(&path);
        let song = Song::load(&path)?;
        Ok((Self { path, loaded, pending: None, next_check: Instant::now() + PERIOD }, song))
    }

    /// Le nouveau morceau, si le fichier vient de changer. Une faute rend une erreur, une seule fois.
    pub fn poll(&mut self) -> Option<Result<Song, LoadError>> {
        if Instant::now() < self.next_check {
            return None;
        }
        self.next_check = Instant::now() + PERIOD;

        let current = stamp(&self.path);
        if current == self.loaded {
            self.pending = None;
            return None;
        }
        // Un éditeur vide parfois le fichier avant de l'écrire. Il faut donc voir deux fois le même état pour le croire.
        if self.pending != Some(current) {
            self.pending = Some(current);
            return None;
        }
        self.pending = None;
        self.loaded = current;
        Some(Song::load(&self.path))
    }
}

fn stamp(path: &PathBuf) -> Option<Stamp> {
    let metadata = fs::metadata(path).ok()?;
    Some((metadata.modified().ok()?, metadata.len()))
}
