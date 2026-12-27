//! Ce qu'il faut savoir pour jouer une note : sa hauteur, son instrument et ses réglages.

use std::str::FromStr;
use crate::mini::Atom;
use crate::pattern::Pattern;
use crate::synth::{Drum, Waveform};

/// Ce qui produit le son.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Instrument {
    /// Tient aussi longtemps que la note, à sa hauteur.
    Wave(Waveform),
    /// Un coup : sa durée et sa hauteur sont les siennes, quelle que soit la note.
    Drum(Drum),
}

impl FromStr for Instrument {
    type Err = ();

    /// Les noms sont ceux de Strudel.
    fn from_str(name: &str) -> Result<Self, ()> {
        Ok(match name {
            "sine" => Self::Wave(Waveform::Sine),
            "triangle" | "tri" => Self::Wave(Waveform::Triangle),
            "square" => Self::Wave(Waveform::Square),
            "sawtooth" | "saw" => Self::Wave(Waveform::Sawtooth),
            "white" => Self::Wave(Waveform::WhiteNoise),
            "bd" => Self::Drum(Drum::Kick),
            "sd" => Self::Drum(Drum::Snare),
            "hh" => Self::Drum(Drum::ClosedHat),
            "oh" => Self::Drum(Drum::OpenHat),
            "cp" => Self::Drum(Drum::Clap),
            "rim" => Self::Drum(Drum::Rim),
            _ => return Err(()),
        })
    }
}

/// Une note et ses réglages. Les durées sont en secondes, les filtres en hertz.
///
/// Sans aucun pointeur, donc copiable vers le thread audio sans rien allouer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Note {
    pub instrument: Instrument,
    /// En demi-tons, à la façon du MIDI : 60 est le do du milieu du piano, et 69 le la à 440 Hz.
    pub pitch: f32,
    /// Le volume, 1 par défaut.
    pub gain: f32,
    /// De 0 à gauche à 1 à droite.
    pub pan: f32,
    /// Le temps de monter au plein volume.
    pub attack: f32,
    /// Le temps de redescendre jusqu'à `sustain`.
    pub decay: f32,
    /// Le volume tenu jusqu'à la fin de la note, de 0 à 1.
    pub sustain: f32,
    /// Le temps de s'éteindre, une fois la note finie.
    pub release: f32,
    /// Retire ce qui est au-dessus de cette fréquence.
    pub low_pass: Option<f32>,
    /// Fait ressortir ce qui est autour de `low_pass`, en décibels. C'est le son « acide » de la techno.
    pub low_pass_resonance: f32,
    /// Retire ce qui est au-dessous de cette fréquence.
    pub high_pass: Option<f32>,
}

impl Default for Note {
    fn default() -> Self {
        Self {
            instrument: Instrument::Wave(Waveform::Triangle),
            pitch: 60.0,
            gain: 1.0,
            pan: 0.5,
            attack: 0.005,
            decay: 0.1,
            sustain: 0.7,
            release: 0.05,
            low_pass: None,
            low_pass_resonance: 0.0,
            high_pass: None,
        }
    }
}

impl Note {
    /// Une octave de plus, soit 12 demi-tons, double la fréquence.
    pub fn frequency(&self) -> f32 {
        440.0 * 2.0f32.powf((self.pitch - 69.0) / 12.0)
    }
}

/// Un réglage qu'un motif peut changer, note après note.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Control {
    Sound,
    Note,
    Gain,
    Pan,
    Attack,
    Decay,
    Sustain,
    Release,
    /// Les quatre réglages de l'enveloppe à la fois : `.01:.1:.5:.2`.
    Envelope,
    LowPass,
    LowPassResonance,
    HighPass,
}

impl FromStr for Control {
    type Err = ();

    /// Les noms des fonctions de Strudel, avec leurs synonymes.
    fn from_str(name: &str) -> Result<Self, ()> {
        Ok(match name {
            "s" | "sound" => Self::Sound,
            "note" => Self::Note,
            "gain" => Self::Gain,
            "pan" => Self::Pan,
            "attack" | "att" => Self::Attack,
            "decay" | "dec" => Self::Decay,
            "sustain" | "sus" => Self::Sustain,
            "release" | "rel" => Self::Release,
            "adsr" => Self::Envelope,
            "lpf" | "cutoff" | "ctf" | "lp" => Self::LowPass,
            "lpq" | "resonance" => Self::LowPassResonance,
            "hpf" | "hp" | "hcutoff" => Self::HighPass,
            _ => return Err(()),
        })
    }
}

impl Control {
    /// Le réglage fait par cette valeur, ou `None` si elle n'a pas de sens ici, comme un mot pour un volume.
    ///
    /// Un nombre hors limites est ramené à la limite : un réglage qui bouge en direct dépasse facilement.
    pub fn read(self, value: &Atom) -> Option<Setting> {
        Some(match self {
            Self::Sound => return read_sound(value),
            Self::Note => Setting::Pitch(read_pitch(value)?),
            Self::Gain => Setting::Gain(number(value)?.clamp(0.0, 4.0)),
            Self::Pan => Setting::Pan(number(value)?.clamp(0.0, 1.0)),
            Self::Attack => Setting::Attack(seconds(value)?),
            Self::Decay => Setting::Decay(seconds(value)?),
            Self::Sustain => Setting::Sustain(number(value)?.clamp(0.0, 1.0)),
            Self::Release => Setting::Release(seconds(value)?),
            Self::Envelope => return read_envelope(value),
            Self::LowPass => Setting::LowPass(number(value)?.max(0.0)),
            Self::LowPassResonance => Setting::LowPassResonance(number(value)?.clamp(0.0, 40.0)),
            Self::HighPass => Setting::HighPass(number(value)?.max(0.0)),
        })
    }
}

/// Un [`Control`] et sa valeur, déjà vérifiée.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Setting {
    /// `bd:3:0.5` : l'instrument, sa variante et son volume. Nos instruments n'ont pas de variante, donc elle est ignorée.
    Sound(Instrument, Option<f32>),
    Pitch(f32),
    Gain(f32),
    Pan(f32),
    Attack(f32),
    Decay(f32),
    Sustain(f32),
    Release(f32),
    /// Ce qui manque à la fin ne change pas.
    Envelope {
        attack: f32,
        decay: Option<f32>,
        sustain: Option<f32>,
        release: Option<f32>,
    },
    LowPass(f32),
    LowPassResonance(f32),
    HighPass(f32),
}

impl Setting {
    pub fn apply(self, note: &mut Note) {
        match self {
            Self::Sound(instrument, gain) => {
                note.instrument = instrument;
                note.gain = gain.unwrap_or(note.gain);
            }
            Self::Pitch(pitch) => note.pitch = pitch,
            Self::Gain(gain) => note.gain = gain,
            Self::Pan(pan) => note.pan = pan,
            Self::Attack(attack) => note.attack = attack,
            Self::Decay(decay) => note.decay = decay,
            Self::Sustain(sustain) => note.sustain = sustain,
            Self::Release(release) => note.release = release,
            Self::Envelope { attack, decay, sustain, release } => {
                note.attack = attack;
                note.decay = decay.unwrap_or(note.decay);
                note.sustain = sustain.unwrap_or(note.sustain);
                note.release = release.unwrap_or(note.release);
            }
            Self::LowPass(frequency) => note.low_pass = Some(frequency),
            Self::LowPassResonance(resonance) => note.low_pass_resonance = resonance,
            Self::HighPass(frequency) => note.high_pass = Some(frequency),
        }
    }
}

impl Pattern<Note> {
    /// Des notes, dont `control` reçoit les valeurs de `values`. Une valeur qui n'a pas de sens ne donne pas de note.
    pub fn notes(control: Control, values: Pattern<Atom>) -> Self {
        values.filter_map(move |value| {
            let mut note = Note::default();
            control.read(&value)?.apply(&mut note);
            Some(note)
        })
    }

    /// Ajoute un réglage à ces notes, qui gardent leur rythme. Une valeur qui n'a pas de sens laisse la note comme elle est.
    pub fn with(self, control: Control, values: Pattern<Atom>) -> Self {
        self.combine(values, move |note, value| {
            let mut note = *note;
            if let Some(setting) = control.read(&value) {
                setting.apply(&mut note);
            }
            note
        })
    }
}

fn number(value: &Atom) -> Option<f32> {
    match value {
        Atom::Number(number) => Some(number.to_f64() as f32),
        Atom::Word(_) | Atom::List(_) => None,
    }
}

/// Au-delà d'une minute, c'est sûrement une faute, et la note occuperait une place pour rien.
fn seconds(value: &Atom) -> Option<f32> {
    Some(number(value)?.clamp(0.0, 60.0))
}

fn read_envelope(value: &Atom) -> Option<Setting> {
    let numbers = match value {
        Atom::List(atoms) => atoms.iter().map(number).collect::<Option<Vec<f32>>>()?,
        single => vec![number(single)?],
    };
    let time = |index: usize| numbers.get(index).map(|time| time.clamp(0.0, 60.0));
    Some(Setting::Envelope { attack: time(0)?, decay: time(1), sustain: numbers.get(2).map(|level| level.clamp(0.0, 1.0)), release: time(3) })
}

fn read_sound(value: &Atom) -> Option<Setting> {
    let (name, gain) = match value {
        Atom::List(atoms) => (atoms.first()?, atoms.get(2).and_then(number)),
        name => (name, None),
    };
    let Atom::Word(name) = name else { return None };
    Some(Setting::Sound(name.parse().ok()?, gain.map(|gain| gain.clamp(0.0, 4.0))))
}

/// `c4`, `eb2`, `c#4` ou un numéro. `b` baisse d'un demi-ton, `#` ou `s` monte d'autant. Sans numéro d'octave, c'est la troisième.
fn read_pitch(value: &Atom) -> Option<f32> {
    let Atom::Word(name) = value else { return number(value).map(|pitch| pitch.clamp(0.0, 135.0)) };

    let mut letters = name.chars();
    let semitone = match letters.next()?.to_ascii_lowercase() {
        'c' => 0,
        'd' => 2,
        'e' => 4,
        'f' => 5,
        'g' => 7,
        'a' => 9,
        'b' => 11,
        _ => return None,
    };

    let rest = letters.as_str();
    let octave_begin = rest.find(|letter| !matches!(letter, 'b' | '#' | 's')).unwrap_or(rest.len());
    let (accidentals, octave) = rest.split_at(octave_begin);
    let shift: i32 = accidentals.chars().map(|accidental| if accidental == 'b' { -1 } else { 1 }).sum();
    let octave: i32 = if octave.is_empty() { 3 } else { octave.parse().ok().filter(|octave| (-1..=10).contains(octave))? };

    let pitch = (octave + 1) * 12 + semitone + shift;
    (0..=135).contains(&pitch).then_some(pitch as f32)
}
