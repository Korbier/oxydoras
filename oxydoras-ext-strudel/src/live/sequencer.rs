//! Ce qui transforme le morceau en notes, un peu avant qu'elles se jouent.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use rtrb::{Producer, RingBuffer};
use crate::fraction::Fraction;
use crate::live::controls::{Names, TrackSlot};
use crate::live::engine::Command;
use crate::live::{Controls, Engine};
use crate::note::Note;
use crate::pattern::{Event, Span};
use crate::song::Song;
use crate::synth::{MAX_TRACKS, Voice};

/// L'avance sur le son, en fraction de seconde : 1/10. Plus courte, un PC chargé ferait des trous ; plus longue, un paramètre tarderait à s'entendre.
const LOOKAHEAD: u32 = 10;

/// Les notes et les ordres en attente. Les 100 ms d'avance en contiennent rarement plus de quelques dizaines.
const QUEUE_LENGTH: usize = 2048;

/// Avance dans le morceau, et envoie ses notes à un [`Engine`]. `oxydoras_core::audio` s'en occupe pour un jeu ; seul, il
/// sert aux tests, ou à une autre sortie que la carte son.
pub struct Sequencer {
    song: Song,
    controls: Controls,
    output: Option<Output>,
    clock: Clock,
    /// Tout ce qui est avant cet instant a été envoyé.
    head: Fraction,
    /// La durée interrogée à chaque fois, en cycles.
    step: Fraction,
    /// Donne un bruit différent à chaque coup.
    seed: u32,
    reported_overflow: bool,
}

/// Le lien vers le thread audio.
struct Output {
    commands: Producer<Command>,
    played: Arc<AtomicU64>,
    sample_rate: u32,
}

/// Fait correspondre un instant du morceau et un échantillon. Le reste s'en déduit par le tempo.
struct Clock {
    cycle: Fraction,
    sample: u64,
}

impl Sequencer {
    /// # Panics
    ///
    /// Si le tempo n'est pas plus grand que 0.
    pub fn new(song: Song) -> Self {
        let mut sequencer = Self {
            song: Song::new(Vec::new()),
            controls: Controls::new(),
            output: None,
            clock: Clock { cycle: Fraction::ZERO, sample: 0 },
            head: Fraction::ZERO,
            step: Fraction::ONE,
            seed: 0,
            reported_overflow: false,
        };
        sequencer.replace(song);
        sequencer
    }

    /// De quoi changer les pistes et les paramètres, depuis un autre thread s'il le faut.
    pub fn controls(&self) -> &Controls {
        &self.controls
    }

    /// Prépare une nouvelle sortie, qui remplace la précédente. Le morceau continue où il en était.
    pub fn connect(&mut self, sample_rate: u32) -> Engine {
        let (producer, consumer) = RingBuffer::new(QUEUE_LENGTH);
        let played = Arc::new(AtomicU64::new(0));
        self.output = Some(Output { commands: producer, played: played.clone(), sample_rate });
        self.clock = Clock { cycle: self.head, sample: 0 };
        Engine::new(consumer, self.controls.clone(), played, sample_rate)
    }

    /// Remplace le morceau, sans revenir au début. Les notes déjà parties vont jusqu'au bout, sauf celles des pistes qui disparaissent.
    ///
    /// Une piste ou un paramètre garde ce que le jeu en a fait, sauf si sa valeur dans le fichier vient de changer : c'est alors elle qui compte.
    ///
    /// # Panics
    ///
    /// Si le tempo n'est pas plus grand que 0.
    pub fn replace(&mut self, mut song: Song) {
        assert!(song.cycles_per_second > Fraction::ZERO, "le tempo doit être plus grand que 0");
        if song.tracks.len() > MAX_TRACKS {
            tracing::warn!("le morceau a {} pistes : seules les {MAX_TRACKS} premières se jouent", song.tracks.len());
            song.tracks.truncate(MAX_TRACKS);
        }

        // La partie déjà envoyée garde l'ancien tempo.
        self.clock = Clock { cycle: self.head, sample: self.sample_at(self.head) };
        self.step = step(song.cycles_per_second);
        self.reported_overflow = false;

        let mut names = self.controls.names();
        for track in names.tracks.iter().filter(|old| song.tracks.iter().all(|track| track.name != old.name)) {
            if let Some(output) = &mut self.output {
                // La file garde toujours de la place pour cet ordre, voir `send`.
                _ = output.commands.push(Command::Stop { track: track.slot });
            }
        }

        let mut free_slots: Vec<usize> = (0..MAX_TRACKS).filter(|slot| !names.tracks.iter().any(|old| old.slot == *slot && song.tracks.iter().any(|track| track.name == old.name))).collect();
        let mut tracks: Vec<TrackSlot> = Vec::with_capacity(song.tracks.len());
        for track in &song.tracks {
            // Deux pistes du même nom, possibles dans un morceau écrit en Rust, ne partagent pas leur case.
            let old = names.tracks.iter().find(|old| old.name == track.name && !tracks.iter().any(|new| new.slot == old.slot));
            let slot = match old {
                Some(old) => old.slot,
                None => free_slots.pop().expect("il y a autant de cases que de pistes"),
            };
            if old.is_none_or(|old| old.muted_in_file != track.muted) {
                self.controls.set_audible(slot, !track.muted);
            }
            tracks.push(TrackSlot { name: track.name.clone(), slot, muted_in_file: track.muted });
        }

        for param in &song.params {
            if let Some(old) = names.params.iter().find(|old| old.name() == param.name() && old.default() == param.default()) {
                param.set(old.get());
            }
        }

        *names = Names { tracks, params: song.params.clone(), ..Names::default() };
        drop(names);
        self.song = song;
    }

    /// Envoie les notes des 100 prochaines millisecondes. À appeler bien plus souvent que cela. Sans sortie, ne fait rien.
    pub fn advance(&mut self) {
        let Some(output) = &self.output else { return };
        let played = output.played.load(Ordering::Relaxed);
        let target = played + u64::from(output.sample_rate / LOOKAHEAD);

        while self.sample_at(self.head) < target {
            let window = Span::new(self.head, self.head + self.step);
            // Après un long blocage, ce qui aurait déjà dû se jouer est sauté : tout envoyer d'un coup ferait un vacarme.
            if self.sample_at(window.end) > played {
                self.send(window);
            }
            self.head = window.end;
        }
    }

    fn send(&mut self, window: Span) {
        let names = self.controls.names();
        let slots: Vec<usize> = names.tracks.iter().map(|track| track.slot).collect();
        // Le jeu n'a pas à attendre la fin du calcul.
        drop(names);

        // Une piste coupée est envoyée aussi : son retour est alors immédiat.
        let mut notes: Vec<(usize, Event<Note>)> = self.song.tracks.iter().zip(slots).flat_map(|(track, slot)| track.notes.query(window).into_iter().filter(Event::has_onset).map(move |event| (slot, event))).collect();
        notes.sort_by_key(|(_, event)| event.whole.begin);

        for (track, event) in notes {
            let sample = self.sample_at(event.whole.begin);
            let duration = (event.whole.duration() / self.song.cycles_per_second).to_f64() as f32;
            self.seed = self.seed.wrapping_add(1);

            let Some(output) = &mut self.output else { return };
            // Les dernières places sont pour les pistes à arrêter : un ordre perdu laisserait sonner une piste qui n'existe plus.
            if output.commands.slots() > MAX_TRACKS {
                _ = output.commands.push(Command::Start { voice: Voice::new(&event.value, duration, output.sample_rate as f32, self.seed), track, sample });
            } else if !self.reported_overflow {
                self.reported_overflow = true;
                tracing::warn!("trop de notes à la fois : certaines ne se jouent pas");
            }
        }
    }

    fn sample_at(&self, cycle: Fraction) -> u64 {
        let sample_rate = self.output.as_ref().map_or(0, |output| output.sample_rate);
        let samples = (cycle - self.clock.cycle) / self.song.cycles_per_second * Fraction::from(i64::from(sample_rate));
        self.clock.sample + samples.floor().max(0) as u64
    }
}

/// Environ 25 ms : plus long, un paramètre serait lu trop tôt. Une puissance de 2 garde des fractions simples, même après des heures.
fn step(cycles_per_second: Fraction) -> Fraction {
    let mut step = Fraction::ONE;
    while step / cycles_per_second > Fraction::new(1, 40) {
        step = step / 2.into();
    }
    step
}
