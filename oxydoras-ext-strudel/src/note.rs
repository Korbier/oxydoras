//! Ce qu'il faut savoir pour jouer une note : sa hauteur, son instrument et ses réglages.

use std::str::FromStr;
use crate::mini::Atom;
use crate::pattern::Pattern;
use crate::synth::{Drum, MAX_DELAY, MAX_ORBITS, MAX_UNISON, Waveform};

/// Ce qui produit le son.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Instrument {
    /// Tient aussi longtemps que la note, à sa hauteur.
    Wave(Waveform),
    /// Plusieurs dents de scie presque à la même hauteur, réparties entre les deux oreilles. Voir [`Unison`].
    Supersaw,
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
            "supersaw" => Self::Supersaw,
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
    pub low_pass_steep: bool,
    pub low_pass_sweep: Sweep,
    /// Retire ce qui est au-dessous de cette fréquence.
    pub high_pass: Option<f32>,
    pub unison: Unison,
    pub effects: Effects,
    pub duck: Duck,
}

/// Le mouvement du filtre passe-bas pendant la note : il part de sa fréquence, monte, redescend, comme le volume avec son enveloppe.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sweep {
    /// Jusqu'où il monte. Une octave double la fréquence ; un nombre négatif la fait descendre.
    pub octaves: f32,
    pub attack: f32,
    pub decay: f32,
    pub sustain: f32,
    pub release: f32,
}

/// Les ondes de [`Instrument::Supersaw`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Unison {
    pub voices: usize,
    /// L'écart entre la plus grave et la plus aiguë, en demi-tons.
    pub detune: f32,
    /// Leur place entre les deux oreilles : 0 au centre, 1 des deux côtés.
    pub spread: f32,
}

/// Ce qui arrive au son après les filtres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Effects {
    /// La saturation, qui écrase les pics et ajoute du grain. 0 ne change rien, 10 ne laisse presque plus rien de l'onde de départ.
    pub distort: f32,
    /// Le volume après la saturation, qui rend le son plus fort.
    pub distort_volume: f32,
    /// Le groupe dont la note partage l'écho et la réverbération, à partir de 1.
    pub orbit: usize,
    /// Ce qui part dans l'écho, de 0 à 1.
    pub delay: f32,
    /// Le temps entre deux échos, en secondes.
    pub delay_time: f32,
    /// Ce qui reste d'un écho au suivant.
    pub delay_feedback: f32,
    /// Ce qui part dans la réverbération, de 0 à 1.
    pub room: f32,
    /// À peu près le temps, en secondes, que la réverbération met à s'éteindre.
    pub room_size: f32,
}

/// Baisse d'autres orbites au départ de la note, puis les laisse revenir. C'est le « pompage » de la musique électro.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Duck {
    /// Un bit par orbite : le premier pour l'orbite 1. Une liste obligerait à allouer.
    pub orbits: u16,
    /// 1 les coupe entièrement.
    pub depth: f32,
    /// Le temps de revenir, en secondes.
    pub attack: f32,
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
            low_pass_steep: false,
            low_pass_sweep: Sweep { octaves: 0.0, attack: 0.005, decay: 0.14, sustain: 0.0, release: 0.1 },
            high_pass: None,
            unison: Unison { voices: 5, detune: 0.18, spread: 0.6 },
            effects: Effects {
                distort: 0.0,
                distort_volume: 1.0,
                orbit: 1,
                delay: 0.0,
                delay_time: 0.25,
                delay_feedback: 0.5,
                room: 0.0,
                room_size: 2.0,
            },
            duck: Duck { orbits: 0, depth: 1.0, attack: 0.1 },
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
    LowPassType,
    SweepDepth,
    SweepAttack,
    SweepDecay,
    SweepSustain,
    SweepRelease,
    HighPass,
    UnisonVoices,
    UnisonDetune,
    UnisonSpread,
    Distort,
    Orbit,
    Delay,
    DelayTime,
    DelayFeedback,
    Room,
    RoomSize,
    Duck,
    DuckDepth,
    DuckAttack,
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
            "ftype" => Self::LowPassType,
            "lpenv" | "lpe" => Self::SweepDepth,
            "lpattack" | "lpa" => Self::SweepAttack,
            "lpdecay" | "lpd" => Self::SweepDecay,
            "lpsustain" | "lps" => Self::SweepSustain,
            "lprelease" | "lpr" => Self::SweepRelease,
            "hpf" | "hp" | "hcutoff" => Self::HighPass,
            "unison" => Self::UnisonVoices,
            "detune" | "det" => Self::UnisonDetune,
            "spread" => Self::UnisonSpread,
            "distort" | "dist" => Self::Distort,
            "orbit" | "o" => Self::Orbit,
            "delay" => Self::Delay,
            "delaytime" | "delayt" | "dt" => Self::DelayTime,
            "delayfeedback" | "delayfb" | "dfb" => Self::DelayFeedback,
            "room" => Self::Room,
            "roomsize" | "rsize" | "sz" | "size" => Self::RoomSize,
            "duck" | "duckorbit" => Self::Duck,
            "duckdepth" => Self::DuckDepth,
            "duckattack" | "duckatt" | "datt" => Self::DuckAttack,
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
            Self::Envelope => {
                let [attack, decay, sustain, release] = numbers(value)?;
                let time = |time: f32| time.clamp(0.0, MAX_SECONDS);
                Setting::Envelope {
                    attack: time(attack?),
                    decay: decay.map(time),
                    sustain: sustain.map(|level| level.clamp(0.0, 1.0)),
                    release: release.map(time),
                }
            }
            Self::LowPass => {
                let [frequency, resonance, octaves] = numbers(value)?;
                Setting::LowPass {
                    frequency: frequency?.max(0.0),
                    resonance: resonance.map(|resonance| resonance.clamp(0.0, 40.0)),
                    octaves: octaves.map(|octaves| octaves.clamp(-10.0, 10.0)),
                }
            }
            Self::LowPassResonance => Setting::LowPassResonance(number(value)?.clamp(0.0, 40.0)),
            // `ladder`, le filtre des vieux synthétiseurs Moog, n'a pas d'équivalent ici : `24db` a la même pente.
            Self::LowPassType => Setting::LowPassSteep(match value {
                Atom::Word(name) => match name.as_str() {
                    "12db" => false,
                    "24db" | "ladder" => true,
                    _ => return None,
                },
                value => number(value)? >= 1.0,
            }),
            Self::SweepDepth => Setting::SweepDepth(number(value)?.clamp(-10.0, 10.0)),
            Self::SweepAttack => Setting::SweepAttack(seconds(value)?),
            Self::SweepDecay => Setting::SweepDecay(seconds(value)?),
            Self::SweepSustain => Setting::SweepSustain(number(value)?.clamp(0.0, 1.0)),
            Self::SweepRelease => Setting::SweepRelease(seconds(value)?),
            Self::HighPass => Setting::HighPass(number(value)?.max(0.0)),
            Self::UnisonVoices => Setting::UnisonVoices(number(value)?.clamp(1.0, MAX_UNISON as f32) as usize),
            Self::UnisonDetune => Setting::UnisonDetune(number(value)?.clamp(0.0, 24.0)),
            Self::UnisonSpread => Setting::UnisonSpread(number(value)?.clamp(0.0, 1.0)),
            Self::Distort => {
                let [amount, volume] = numbers(value)?;
                Setting::Distort { amount: amount?.clamp(0.0, 10.0), volume: volume.map(|volume| volume.clamp(0.0, 4.0)) }
            }
            Self::Orbit => Setting::Orbit(orbit(number(value)?)),
            Self::Delay => {
                let [send, time, feedback] = numbers(value)?;
                Setting::Delay { send: send?.clamp(0.0, 1.0), time: time.map(delay_time), feedback: feedback.map(delay_feedback) }
            }
            Self::DelayTime => Setting::DelayTime(delay_time(number(value)?)),
            Self::DelayFeedback => Setting::DelayFeedback(delay_feedback(number(value)?)),
            Self::Room => {
                let [send, size] = numbers(value)?;
                Setting::Room { send: send?.clamp(0.0, 1.0), size: size.map(room_size) }
            }
            Self::RoomSize => Setting::RoomSize(room_size(number(value)?)),
            Self::Duck => Setting::Duck(match value {
                Atom::List(atoms) => atoms.iter().map(|atom| Some(1 << (orbit(number(atom)?) - 1))).try_fold(0, |orbits, bit: Option<u16>| Some(orbits | bit?))?,
                value => 1 << (orbit(number(value)?) - 1),
            }),
            Self::DuckDepth => Setting::DuckDepth(number(value)?.clamp(0.0, 1.0)),
            Self::DuckAttack => Setting::DuckAttack(seconds(value)?),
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
    LowPass {
        frequency: f32,
        resonance: Option<f32>,
        octaves: Option<f32>,
    },
    LowPassResonance(f32),
    LowPassSteep(bool),
    SweepDepth(f32),
    SweepAttack(f32),
    SweepDecay(f32),
    SweepSustain(f32),
    SweepRelease(f32),
    HighPass(f32),
    UnisonVoices(usize),
    UnisonDetune(f32),
    UnisonSpread(f32),
    Distort {
        amount: f32,
        volume: Option<f32>,
    },
    Orbit(usize),
    Delay {
        send: f32,
        time: Option<f32>,
        feedback: Option<f32>,
    },
    DelayTime(f32),
    DelayFeedback(f32),
    Room {
        send: f32,
        size: Option<f32>,
    },
    RoomSize(f32),
    /// Un bit par orbite, comme dans [`Duck`].
    Duck(u16),
    DuckDepth(f32),
    DuckAttack(f32),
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
            Self::LowPass { frequency, resonance, octaves } => {
                note.low_pass = Some(frequency);
                note.low_pass_resonance = resonance.unwrap_or(note.low_pass_resonance);
                note.low_pass_sweep.octaves = octaves.unwrap_or(note.low_pass_sweep.octaves);
            }
            Self::LowPassResonance(resonance) => note.low_pass_resonance = resonance,
            Self::LowPassSteep(steep) => note.low_pass_steep = steep,
            Self::SweepDepth(octaves) => note.low_pass_sweep.octaves = octaves,
            Self::SweepAttack(attack) => note.low_pass_sweep.attack = attack,
            Self::SweepDecay(decay) => note.low_pass_sweep.decay = decay,
            Self::SweepSustain(sustain) => note.low_pass_sweep.sustain = sustain,
            Self::SweepRelease(release) => note.low_pass_sweep.release = release,
            Self::HighPass(frequency) => note.high_pass = Some(frequency),
            Self::UnisonVoices(voices) => note.unison.voices = voices,
            Self::UnisonDetune(detune) => note.unison.detune = detune,
            Self::UnisonSpread(spread) => note.unison.spread = spread,
            Self::Distort { amount, volume } => {
                note.effects.distort = amount;
                note.effects.distort_volume = volume.unwrap_or(note.effects.distort_volume);
            }
            Self::Orbit(orbit) => note.effects.orbit = orbit,
            Self::Delay { send, time, feedback } => {
                note.effects.delay = send;
                note.effects.delay_time = time.unwrap_or(note.effects.delay_time);
                note.effects.delay_feedback = feedback.unwrap_or(note.effects.delay_feedback);
            }
            Self::DelayTime(time) => note.effects.delay_time = time,
            Self::DelayFeedback(feedback) => note.effects.delay_feedback = feedback,
            Self::Room { send, size } => {
                note.effects.room = send;
                note.effects.room_size = size.unwrap_or(note.effects.room_size);
            }
            Self::RoomSize(size) => note.effects.room_size = size,
            Self::Duck(orbits) => note.duck.orbits = orbits,
            Self::DuckDepth(depth) => note.duck.depth = depth,
            Self::DuckAttack(attack) => note.duck.attack = attack,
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
const MAX_SECONDS: f32 = 60.0;

fn seconds(value: &Atom) -> Option<f32> {
    Some(number(value)?.clamp(0.0, MAX_SECONDS))
}

/// Les nombres d'une liste comme `.5:.25:.6`, dont la fin peut manquer. Un nombre seul est une liste d'un nombre.
fn numbers<const N: usize>(value: &Atom) -> Option<[Option<f32>; N]> {
    let atoms = match value {
        Atom::List(atoms) => atoms.as_slice(),
        single => std::slice::from_ref(single),
    };
    let mut numbers = [None; N];
    for (slot, atom) in numbers.iter_mut().zip(atoms) {
        *slot = Some(number(atom)?);
    }
    Some(numbers)
}

fn orbit(number: f32) -> usize {
    number.clamp(1.0, MAX_ORBITS as f32) as usize
}

/// Au-dessous d'une milliseconde, ce n'est plus un écho mais une note.
fn delay_time(seconds: f32) -> f32 {
    seconds.clamp(0.001, MAX_DELAY)
}

/// À 1, l'écho ne s'arrêterait jamais ; au-delà, il deviendrait de plus en plus fort.
fn delay_feedback(feedback: f32) -> f32 {
    feedback.clamp(0.0, 0.9)
}

fn room_size(size: f32) -> f32 {
    size.clamp(0.1, 10.0)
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
