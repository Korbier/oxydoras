//! Les paramètres d'un morceau, que le jeu change pendant la lecture.

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use crate::fraction::Fraction;
use crate::mini::Atom;
use crate::pattern::{Event, Pattern, Span};

/// Un nombre que le jeu change pendant la lecture, comme l'uniform d'un shader. Dans le morceau : `const tension = slider(0.2, 0, 1)`.
///
/// Les copies partagent la même valeur : le jeu en garde une, et le motif lit l'autre au départ de chaque note.
#[derive(Debug, Clone)]
pub struct Param {
    name: String,
    min: f32,
    max: f32,
    default: f32,
    /// Les bits d'un `f32` : il n'existe pas d'`AtomicF32`. Un `Mutex` pourrait faire attendre le thread qui calcule la musique.
    value: Arc<AtomicU32>,
}

impl Param {
    pub(crate) fn new(name: impl Into<String>, value: f32, min: f32, max: f32) -> Self {
        let param = Self { name: name.into(), min, max, default: value, value: Arc::new(AtomicU32::new(min.to_bits())) };
        param.set(value);
        param
    }

    pub(crate) fn renamed(self, name: impl Into<String>) -> Self {
        Self { name: name.into(), ..self }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// Les limites écrites dans le morceau.
    pub fn range(&self) -> (f32, f32) {
        (self.min, self.max)
    }

    /// La valeur de départ, écrite dans le morceau.
    pub fn default(&self) -> f32 {
        self.default
    }

    pub fn get(&self) -> f32 {
        // `Relaxed` : la valeur est seule, elle n'annonce aucune autre donnée à lire ensuite.
        f32::from_bits(self.value.load(Ordering::Relaxed))
    }

    /// Une valeur hors des limites est ramenée à la limite. `NaN` ne change rien.
    pub fn set(&self, value: f32) {
        if !value.is_nan() {
            self.value.store(value.clamp(self.min, self.max).to_bits(), Ordering::Relaxed);
        }
    }

    pub(crate) fn pattern(&self) -> Pattern<Atom> {
        let param = self.clone();
        Pattern::new(move |span| {
            vec![Event {
                whole: Span::cycle(span.begin.floor()),
                part: span,
                value: Atom::Number(Fraction::from_f64(param.get().into())),
            }]
        })
    }
}
