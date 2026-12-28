//! Le thread qui prépare la musique et transmet les bruitages. Il possède aussi la carte son : l'ouvrir peut prendre du temps, et le jeu n'a pas à l'attendre.

use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};
use oxydoras_ext_strudel::live::Sequencer;
use crate::audio::device::Device;
use crate::audio::mixer::{Fader, Mixer, MixerLink, Source};
use crate::audio::song_watcher::SongWatcher;
use crate::audio::sound::{Playback, Sound, SoundVoice};
use crate::error::ErrorReport;

/// Ce que le jeu demande.
pub(super) enum Order {
    Music(Box<Playing>),
    Sound {
        sound: Sound,
        playback: Playback,
        /// L'instant de la demande.
        time: Instant,
    },
}

/// Un morceau en cours.
pub(super) struct Playing {
    pub sequencer: Sequencer,
    pub watcher: SongWatcher,
    pub fader: Arc<Fader>,
}

/// La carte son ouverte, et le lien vers son thread.
struct Output {
    device: Device,
    link: MixerLink,
    sample_rate: u32,
}

/// Tourne jusqu'à la destruction d'[`Audio`](crate::audio::Audio).
pub(super) fn run(orders: &Receiver<Order>, master: &Arc<Fader>) {
    /// Bien plus court que l'avance des séquenceurs, qui est de 100 ms.
    const PERIOD: Duration = Duration::from_millis(10);
    /// Pendant que la carte son s'ouvre, les demandes s'accumulent. Un choc entendu bien après l'image serait pire que pas de choc.
    const MAX_LATENESS: Duration = Duration::from_millis(100);
    const RETRY: Duration = Duration::from_secs(1);

    let mut songs: Vec<Playing> = Vec::new();
    let mut output: Option<Output> = None;
    let mut next_try = Instant::now();
    let mut last_error = String::new();

    loop {
        if output.as_ref().is_some_and(|output| output.device.is_lost()) {
            tracing::warn!("la sortie son a changé ou disparu : on en cherche une autre");
            output = None;
        }
        if output.is_none() && Instant::now() >= next_try {
            match open(&mut songs, master) {
                Ok(opened) => {
                    output = Some(opened);
                    last_error.clear();
                }
                // Le même problème revient à chaque essai : un seul message suffit.
                Err(error) if error == last_error => {}
                Err(error) => {
                    tracing::warn!("pas de son : {error}");
                    last_error = error;
                }
            }
            next_try = Instant::now() + RETRY;
        }

        for song in &mut songs {
            match song.watcher.poll() {
                Some(Ok(new_song)) => {
                    song.sequencer.replace(new_song);
                    tracing::info!("morceau relu : {}", song.watcher.path().display());
                }
                Some(Err(error)) => tracing::error!("{}\nL'ancien morceau continue", ErrorReport::from(error)),
                None => {}
            }
            song.sequencer.advance();
        }
        if let Some(output) = &mut output {
            output.link.clean_up();
        }
        // Sans carte son, personne ne dira qu'un morceau arrêté a fini de s'éteindre.
        songs.retain(|song| !song.fader.is_finished() && !(output.is_none() && song.fader.is_stopped()));

        // Une demande réveille ce thread aussitôt : un bruitage n'attend pas la fin de `PERIOD`.
        match orders.recv_timeout(PERIOD) {
            Ok(Order::Music(mut song)) => {
                if let Some(output) = &mut output {
                    connect(&mut song, &mut output.link, output.sample_rate);
                }
                songs.push(*song);
            }
            Ok(Order::Sound { sound, playback, time }) => {
                // Un refus n'est pas signalé : il y a déjà bien assez de bruit, et le jeu n'y peut rien.
                if let Some(output) = &mut output
                    && time.elapsed() <= MAX_LATENESS
                {
                    output.link.add_sound(SoundVoice::new(sound, playback, output.sample_rate));
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }

    if output.is_some() {
        // Couper la carte son en plein milieu d'une note ferait un clic. Le temps du fondu, et de vider ce qu'elle a déjà reçu.
        thread::sleep(Duration::from_millis(80));
    }
}

/// Ouvre la carte son, et y rebranche les morceaux en cours.
fn open(songs: &mut Vec<Playing>, master: &Arc<Fader>) -> Result<Output, String> {
    // Un morceau arrêté avant le changement n'a pas à revenir.
    songs.retain(|song| !song.fader.is_stopped());

    let mut link = None;
    let mut sample_rate = 0;
    let device = Device::open(|rate| {
        let (mixer, mut new_link) = Mixer::new(master.clone(), rate);
        for song in &mut *songs {
            connect(song, &mut new_link, rate);
        }
        link = Some(new_link);
        sample_rate = rate;
        mixer
    })?;
    let link = link.ok_or("la carte son ne joue rien")?;
    Ok(Output { device, link, sample_rate })
}

fn connect(song: &mut Playing, link: &mut MixerLink, sample_rate: u32) {
    let engine = song.sequencer.connect(sample_rate);
    // Les premières notes sont prêtes avant que la carte son ne les demande.
    song.sequencer.advance();
    if !link.add(Source::new(engine, song.fader.clone())) {
        tracing::warn!("trop de morceaux à la fois : {} ne se joue pas", song.watcher.path().display());
        song.fader.finish();
    }
}
