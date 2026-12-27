//! Un morceau : des pistes jouées ensemble, au même tempo.

use crate::fraction::Fraction;
use crate::note::Note;
use crate::pattern::{Event, Pattern, Span};
use crate::synth::{Frame, Mixer, Voice};

/// Un instrument et ce qu'il joue. Son nom servira à la couper pendant la lecture.
#[derive(Debug, Clone)]
pub struct Track {
    pub name: String,
    pub notes: Pattern<Note>,
}

impl Track {
    pub fn new(name: impl Into<String>, notes: Pattern<Note>) -> Self {
        Self { name: name.into(), notes }
    }
}

#[derive(Debug, Clone)]
pub struct Song {
    pub tracks: Vec<Track>,
    /// Le tempo. Un cycle contient souvent quatre temps : 1/2 donne alors 120 temps par minute.
    pub cycles_per_second: Fraction,
}

impl Song {
    /// Un cycle dure deux secondes par défaut, comme dans Strudel.
    pub fn new(tracks: Vec<Track>) -> Self {
        Self { tracks, cycles_per_second: Fraction::new(1, 2) }
    }

    /// Calcule tout le son des premiers cycles, et laisse les dernières notes s'éteindre. Pour un fichier ou un test : le jeu, lui, calculera au
    /// fur et à mesure.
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
        let mut events: Vec<Event<Note>> = self.tracks.iter().flat_map(|track| track.notes.query(whole_song)).filter(Event::has_onset).collect();
        events.sort_by_key(|event| event.whole.begin);

        let mut events = events.into_iter().zip(1u32..).peekable();
        let mut mixer = Mixer::new(MAX_VOICES);
        let mut output = Vec::new();
        let length = to_sample(whole_song.end);

        while output.len() < length || !mixer.is_silent() {
            let begin = output.len();
            while let Some((event, seed)) = events.next_if(|(event, _)| to_sample(event.whole.begin) < begin + BLOCK) {
                let duration = (event.whole.duration() / self.cycles_per_second).to_f64() as f32;
                mixer.start(Voice::new(&event.value, duration, sample_rate as f32, seed), to_sample(event.whole.begin) - begin);
            }
            output.resize(begin + BLOCK, Frame::default());
            mixer.fill(&mut output[begin..]);
        }
        output
    }
}
