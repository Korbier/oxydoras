//! Le volume d'une note au fil du temps.

/// Le volume d'une note au fil du temps, en quatre phases : elle monte (*attack*), redescend (*decay*), tient (*sustain*), puis s'éteint (*release*).
///
/// ```text
///      /\
///     /  \________
///    /            \
///   /              \__
///   A   D    S      R
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Envelope {
    attack: f32,
    decay: f32,
    sustain: f32,
    release: f32,
    /// Quand la note finit, donc quand l'extinction commence.
    duration: f32,
    /// Le volume à cet instant : une note courte peut finir avant d'avoir fini de monter.
    end_level: f32,
}

impl Envelope {
    /// La plus courte montée ou extinction. Plus bref, le volume saute, et on entend un clic.
    const MIN_FADE: f32 = 0.002;
    /// Les descentes suivent `exp(-SHARPNESS * t)`, comme un son naturel. À la fin du temps demandé, il reste moins d'un centième du volume.
    const SHARPNESS: f32 = 5.0;

    /// Les durées sont en secondes.
    pub fn new(attack: f32, decay: f32, sustain: f32, release: f32, duration: f32) -> Self {
        let mut envelope = Self {
            attack: attack.max(Self::MIN_FADE),
            decay: decay.max(Self::MIN_FADE),
            sustain,
            release: release.max(Self::MIN_FADE),
            duration,
            end_level: 0.0,
        };
        envelope.end_level = envelope.held_level(duration);
        envelope
    }

    /// Le volume à l'instant `time`, de 0 à 1. Une simple fonction du temps : elle ne retient rien.
    pub fn level(&self, time: f32) -> f32 {
        if time < self.duration {
            return self.held_level(time);
        }
        let progress = (time - self.duration) / self.release;
        // Le second facteur mène exactement à 0 : l'exponentielle seule n'y arrive jamais, et la couper ferait un petit clic.
        self.end_level * (-Self::SHARPNESS * progress).exp() * (1.0 - progress).max(0.0)
    }

    pub fn is_finished(&self, time: f32) -> bool {
        time >= self.duration + self.release
    }

    fn held_level(&self, time: f32) -> f32 {
        if time < self.attack {
            return time / self.attack;
        }
        self.sustain + (1.0 - self.sustain) * (-Self::SHARPNESS * (time - self.attack) / self.decay).exp()
    }
}
