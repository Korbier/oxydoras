//! Le son : la carte son, le mélange, la musique et les bruitages.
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
//! Et les bruitages, courts et joués une seule fois, quand quelque chose arrive dans le jeu :
//!
//! ```no_run
//! # use oxydoras_core::audio::Audio;
//! # let audio = Audio::new();
//! let brick = audio.load_sound("sounds/brick.strudel")?; // au démarrage
//! audio.play(&brick); // à chaque brique cassée
//! # Ok::<(), oxydoras_core::error::CoreError>(())
//! ```
//!
//! Le calcul du son est dans `oxydoras-ext-strudel`, qui ne connaît ni la carte son ni le jeu. Ici, trois threads se partagent le travail :
//!
//! ```text
//! le jeu ── Audio, Music ──▶ le chef d'orchestre ── notes en avance ──▶ la carte son
//!           Sound            relit les fichiers, ouvre la carte son     calcule et mélange, sans jamais attendre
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
// Hors de Windows, personne ne lit les bruitages.
#[cfg_attr(not(windows), allow(dead_code))]
mod sound;

pub use music::Music;
pub use sound::{Playback, Sound};
pub use oxydoras_ext_strudel::Param;
pub use oxydoras_ext_strudel::live::TrackState;

use std::path::Path;
use std::sync::Arc;
use std::sync::mpsc::{Sender, channel};
use std::thread::{self, JoinHandle};
use std::time::Instant;
use oxydoras_ext_strudel::live::Sequencer;
use crate::audio::conductor::{Order, Playing};
use crate::audio::mixer::Fader;
use crate::audio::song_watcher::SongWatcher;
use crate::error::CoreError;

/// La sortie son du PC, et tout ce qui s'y joue. Le jeu en crée un seul, et le garde jusqu'à la fin.
///
/// Sans carte son, le jeu marche quand même : un message le signale, et le son arrive dès qu'une sortie est branchée.
pub struct Audio {
    master: Arc<Fader>,
    /// `None` seulement pendant `drop`.
    orders: Option<Sender<Order>>,
    thread: Option<JoinHandle<()>>,
}

impl Audio {
    /// Ouvre la sortie par défaut du système, dans un autre thread : le jeu n'a pas à l'attendre.
    pub fn new() -> Self {
        let master = Arc::new(Fader::default());
        let (orders, new_orders) = channel();
        let thread = thread::spawn({
            let master = master.clone();
            move || conductor::run(&new_orders, &master)
        });
        Self { master, orders: Some(orders), thread: Some(thread) }
    }

    /// Joue un morceau en boucle, jusqu'à ce que la [`Music`] rendue soit détruite.
    ///
    /// Le fichier est relu dès qu'il est enregistré. S'il contient alors une faute, l'ancien morceau continue, et les messages donnent la ligne.
    pub fn play_music(&self, path: impl AsRef<Path>) -> Result<Music, CoreError> {
        let (watcher, song) = SongWatcher::open(path.as_ref().into())?;
        let sequencer = Sequencer::new(song);
        let fader = Arc::new(Fader::default());
        let music = Music::new(sequencer.controls().clone(), fader.clone());

        self.send(Order::Music(Box::new(Playing { sequencer, watcher, fader })));
        Ok(music)
    }

    /// Prépare un bruitage, écrit en Strudel comme un morceau très court. Tout est calculé ici : à faire au démarrage, pas pendant la partie.
    ///
    /// Seul le premier cycle compte. Contrairement à un morceau, le fichier n'est pas relu quand il change : il suffit de le recharger.
    pub fn load_sound(&self, path: impl AsRef<Path>) -> Result<Sound, CoreError> {
        Sound::load(path.as_ref())
    }

    /// Joue un bruitage une fois, tout de suite. Le même peut sonner plusieurs fois à la fois.
    pub fn play(&self, sound: &Sound) {
        self.play_with(sound, Playback::default());
    }

    /// Comme [`play`](Self::play), avec un autre volume ou une autre hauteur.
    pub fn play_with(&self, sound: &Sound, playback: Playback) {
        self.send(Order::Sound { sound: sound.clone(), playback, time: Instant::now() });
    }

    fn send(&self, order: Order) {
        // N'échoue que si l'autre thread a paniqué : son message est déjà affiché, et le jeu continue sans son.
        if let Some(orders) = &self.orders {
            _ = orders.send(order);
        }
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
        // L'autre thread s'arrête quand plus personne ne peut rien lui demander.
        self.orders = None;
        if let Some(thread) = self.thread.take() {
            _ = thread.join();
        }
    }
}
