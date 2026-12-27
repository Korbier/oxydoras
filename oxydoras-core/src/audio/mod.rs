//! Le son : la carte son, le mélange et la musique.
//!
//! Le jeu crée un seul [`Audio`], au démarrage, et le garde. Il lui donne les morceaux à jouer, écrits en Strudel :
//!
//! ```no_run
//! use oxydoras_core::audio::Audio;
//!
//! let audio = Audio::new();
//! let music = audio.play_music("music/breakout.strudel")?;
//!
//! music.set_track("lead", true); // la mélodie entre
//! music.set_param("tension", 0.8); // le filtre s'ouvre
//! audio.set_volume(0.5); // le volume général
//! # Ok::<(), oxydoras_core::error::CoreError>(())
//! ```
//!
//! Le calcul de la musique est dans `oxydoras-ext-strudel`, qui ne connaît ni la carte son ni le jeu. Ici, trois threads se partagent le travail :
//!
//! ```text
//! le jeu ── Audio, Music ──▶ le chef d'orchestre ── notes en avance ──▶ la carte son
//!                            relit les fichiers, ouvre la carte son     calcule et mélange, sans jamais attendre
//! ```

mod conductor;
#[cfg_attr(windows, path = "device.rs")]
#[cfg_attr(not(windows), path = "no_device.rs")]
mod device;
// Compilé et testé partout, mais seule la carte son s'en sert.
#[cfg_attr(not(windows), allow(dead_code))]
mod mixer;
mod music;
mod song_watcher;

pub use music::Music;
pub use oxydoras_ext_strudel::Param;
pub use oxydoras_ext_strudel::live::TrackState;

use std::path::Path;
use std::sync::Arc;
use std::sync::mpsc::{Sender, channel};
use std::thread::{self, JoinHandle};
use oxydoras_ext_strudel::live::Sequencer;
use crate::audio::conductor::Playing;
use crate::audio::mixer::Fader;
use crate::audio::song_watcher::SongWatcher;
use crate::error::CoreError;

/// La sortie son du PC, et tout ce qui s'y joue. Le jeu en crée un seul, et le garde jusqu'à la fin.
///
/// Sans carte son, le jeu marche quand même : un message le signale, et le son arrive dès qu'une sortie est branchée.
pub struct Audio {
    master: Arc<Fader>,
    /// `None` seulement pendant `drop`.
    songs: Option<Sender<Playing>>,
    thread: Option<JoinHandle<()>>,
}

impl Audio {
    /// Ouvre la sortie par défaut du système, dans un autre thread : le jeu n'a pas à l'attendre.
    pub fn new() -> Self {
        let master = Arc::new(Fader::default());
        let (songs, new_songs) = channel();
        let thread = thread::spawn({
            let master = master.clone();
            move || conductor::run(&new_songs, &master)
        });
        Self { master, songs: Some(songs), thread: Some(thread) }
    }

    /// Joue un morceau en boucle, jusqu'à ce que la [`Music`] rendue soit détruite.
    ///
    /// Le fichier est relu dès qu'il est enregistré. S'il contient alors une faute, l'ancien morceau continue, et les messages donnent la ligne.
    pub fn play_music(&self, path: impl AsRef<Path>) -> Result<Music, CoreError> {
        let (watcher, song) = SongWatcher::open(path.as_ref().into())?;
        let sequencer = Sequencer::new(song);
        let fader = Arc::new(Fader::default());
        let music = Music::new(sequencer.controls().clone(), fader.clone());

        // N'échoue que si l'autre thread a paniqué : son message est déjà affiché, et le jeu continue sans son.
        if let Some(songs) = &self.songs {
            _ = songs.send(Playing { sequencer, watcher, fader });
        }
        Ok(music)
    }

    /// Le volume général, de 0 à 1. Celui d'un seul morceau est [`Music::set_volume`].
    pub fn set_volume(&self, volume: f32) {
        self.master.set_volume(volume);
    }
}

impl Default for Audio {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for Audio {
    /// Attend que le son s'éteigne, moins d'un dixième de seconde.
    fn drop(&mut self) {
        self.master.stop();
        // L'autre thread s'arrête quand plus personne ne peut lui envoyer de morceau.
        self.songs = None;
        if let Some(thread) = self.thread.take() {
            _ = thread.join();
        }
    }
}
