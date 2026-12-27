//! Un morceau : des pistes jouées ensemble, au même tempo.

use std::fs;
use std::path::Path;
use std::str::FromStr;
use crate::error::{LoadError, SyntaxError};
use crate::fraction::Fraction;
use crate::language;
use crate::note::Note;
use crate::param::Param;
use crate::pattern::{Event, Pattern, Span};
use crate::synth::{Frame, Mixer, Voice};

/// Un instrument et ce qu'il joue. Son nom sert à la couper pendant la lecture.
#[derive(Debug, Clone)]
pub struct Track {
    pub name: String,
    pub notes: Pattern<Note>,
    /// Une piste coupée reste dans le morceau, prête à revenir. Dans le fichier, son nom commence par `_`.
    pub muted: bool,
}

impl Track {
    pub fn new(name: impl Into<String>, notes: Pattern<Note>) -> Self {
        Self { name: name.into(), notes, muted: false }
    }
}

#[derive(Debug, Clone)]
pub struct Song {
    pub tracks: Vec<Track>,
    /// Ce que le jeu peut changer pendant la lecture.
    pub params: Vec<Param>,
    /// Le tempo. Un cycle contient souvent quatre temps : 1/2 donne alors 120 temps par minute.
    pub cycles_per_second: Fraction,
}

impl Song {
    /// Un cycle dure deux secondes par défaut, comme dans Strudel.
    pub fn new(tracks: Vec<Track>) -> Self {
        Self { tracks, params: Vec::new(), cycles_per_second: Fraction::new(1, 2) }
    }

    /// Lit un morceau écrit en Strudel.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, LoadError> {
        let path = path.as_ref();
        let text = fs::read_to_string(path).map_err(|cause| LoadError::File { path: path.into(), cause })?;
        text.parse().map_err(|cause| LoadError::Syntax { path: path.into(), cause })
    }

    pub fn track_mut(&mut self, name: &str) -> Option<&mut Track> {
        self.tracks.iter_mut().find(|track| track.name == name)
    }

    pub fn param(&self, name: &str) -> Option<&Param> {
        self.params.iter().find(|param| param.name() == name)
    }

    /// Calcule tout le son des premiers cycles, et laisse les dernières notes s'éteindre. Pour un fichier ou un test : en direct, [`Player`](crate::Player)
    /// calcule au fur et à mesure.
    ///
    /// # Panics
    ///
    /// Si le tempo n'est pas plus grand que 0.
    pub fn render(&self, cycles: u32, sample_rate: u32) -> Vec<Frame> {
        /// Même un morceau chargé fait rarement sonner plus de quelques dizaines de notes à la fois. Au-delà de cette limite, les suivantes sont perdues.
        const MAX_VOICES: usize = 256;
        /// La taille des morceaux que demande une carte son, à peu près.
        const BLOCK: usize = 512;

        assert!(self.cycles_per_second > Fraction::ZERO, "le tempo doit être plus grand que 0");
        let to_sample = |time: Fraction| (time / self.cycles_per_second * Fraction::from(i64::from(sample_rate))).floor().max(0) as usize;

        let whole_song = Span::new(Fraction::ZERO, i64::from(cycles).into());
        let mut events: Vec<Event<Note>> = self.tracks.iter().filter(|track| !track.muted).flat_map(|track| track.notes.query(whole_song)).filter(Event::has_onset).collect();
        events.sort_by_key(|event| event.whole.begin);

        let mut events = events.into_iter().zip(1u32..).peekable();
        let mut mixer = Mixer::new(MAX_VOICES, sample_rate);
        let mut output = Vec::new();
        let length = to_sample(whole_song.end);

        // Une minute : la plus longue extinction d'une note. Un écho presque sans fin s'arrête là aussi.
        while output.len() < length || (!mixer.is_silent() && output.len() < length + 60 * sample_rate as usize) {
            let begin = output.len();
            while let Some((event, seed)) = events.next_if(|(event, _)| to_sample(event.whole.begin) < begin + BLOCK) {
                let duration = (event.whole.duration() / self.cycles_per_second).to_f64() as f32;
                mixer.start(Voice::new(&event.value, duration, sample_rate as f32, seed), 0, to_sample(event.whole.begin) - begin);
            }
            output.resize(begin + BLOCK, Frame::default());
            mixer.fill(&mut output[begin..]);
        }
        output
    }
}

/// Lit le texte d'un morceau, sans passer par un fichier.
impl FromStr for Song {
    type Err = SyntaxError;

    fn from_str(text: &str) -> Result<Self, SyntaxError> {
        language::run(text)
    }
}
