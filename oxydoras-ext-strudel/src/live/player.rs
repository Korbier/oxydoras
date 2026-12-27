//! La façon la plus simple de jouer un morceau : un fichier, et le reste se fait seul.

use std::error::Error;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use crate::error::LoadError;
use crate::live::device::Device;
use crate::live::watcher::Watcher;
use crate::live::{Controls, Sequencer, TrackState};
use crate::param::Param;

/// Joue un fichier Strudel sur la sortie son du PC, en boucle, jusqu'à ce que cet objet soit détruit.
///
/// Le fichier est relu dès qu'il est enregistré. S'il contient une faute, l'ancien morceau continue, et les messages donnent la ligne.
///
/// ```no_run
/// use oxydoras_ext_strudel::Player;
///
/// let player = Player::open("music/breakout.strudel")?;
/// player.set_track("lead", true); // la mélodie entre
/// player.set_param("tension", 0.8); // le filtre s'ouvre
/// # Ok::<(), oxydoras_ext_strudel::LoadError>(())
/// ```
pub struct Player {
    controls: Controls,
    stop: Arc<AtomicBool>,
    /// `None` seulement pendant `drop`.
    thread: Option<JoinHandle<()>>,
}

impl Player {
    /// Seul le morceau peut donner une erreur. Sans sortie son, le jeu doit marcher quand même : un message le signale, et la musique arrive dès
    /// qu'une sortie est branchée.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, LoadError> {
        let (watcher, song) = Watcher::open(path.as_ref().into())?;
        let sequencer = Sequencer::new(song);
        let controls = sequencer.controls().clone();
        let stop = Arc::new(AtomicBool::new(false));

        let thread = thread::spawn({
            let stop = stop.clone();
            move || run(sequencer, watcher, &stop)
        });
        Ok(Self { controls, stop, thread: Some(thread) })
    }

    /// Voir [`Controls::set_track`].
    pub fn set_track(&self, name: &str, audible: bool) {
        self.controls.set_track(name, audible);
    }

    /// Voir [`Controls::set_param`].
    pub fn set_param(&self, name: &str, value: f32) {
        self.controls.set_param(name, value);
    }

    /// Voir [`Controls::tracks`].
    pub fn tracks(&self) -> Vec<TrackState> {
        self.controls.tracks()
    }

    /// Voir [`Controls::params`].
    pub fn params(&self) -> Vec<Param> {
        self.controls.params()
    }
}

impl Drop for Player {
    /// Attend que la musique s'éteigne, moins d'un dixième de seconde.
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            thread.thread().unpark();
            // Si ce thread a paniqué, le message est déjà affiché, et il n'y a plus rien à arrêter.
            _ = thread.join();
        }
    }
}

/// Le thread du séquenceur. Il possède aussi la sortie son : ouvrir ou fermer celle-ci peut prendre du temps, et le jeu n'a pas à l'attendre.
fn run(mut sequencer: Sequencer, mut watcher: Watcher, stop: &AtomicBool) {
    const PERIOD: Duration = Duration::from_millis(10);
    const RETRY: Duration = Duration::from_secs(1);

    let mut device: Option<Device> = None;
    let mut next_try = Instant::now();
    let mut last_error = String::new();

    while !stop.load(Ordering::Relaxed) {
        if device.as_ref().is_some_and(Device::is_lost) {
            tracing::warn!("la sortie son a changé ou disparu : la musique en cherche une autre");
            device = None;
        }
        if device.is_none() && Instant::now() >= next_try {
            match Device::open(&mut sequencer) {
                Ok(opened) => {
                    device = Some(opened);
                    last_error.clear();
                }
                // Le même problème revient à chaque essai : un seul message suffit.
                Err(error) if error == last_error => {}
                Err(error) => {
                    tracing::warn!("pas de musique : {error}");
                    last_error = error;
                }
            }
            next_try = Instant::now() + RETRY;
        }

        match watcher.poll() {
            Some(Ok(song)) => {
                sequencer.replace(song);
                tracing::info!("morceau relu");
            }
            Some(Err(error)) => tracing::error!("{error} : {}. L'ancien morceau continue", error.source().map(ToString::to_string).unwrap_or_default()),
            None => {}
        }

        sequencer.advance();
        thread::park_timeout(PERIOD);
    }

    if device.is_some() {
        // Couper la carte son en plein milieu d'une note ferait un clic. Le temps du fondu, et de vider ce qu'elle a déjà reçu.
        sequencer.controls().finish();
        thread::sleep(Duration::from_millis(80));
    }
}
