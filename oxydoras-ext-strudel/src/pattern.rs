//! Le motif : une fonction du temps, qui dit ce qui se joue pendant un intervalle.

use std::fmt::{Debug, Formatter};
use std::sync::Arc;
use crate::fraction::Fraction;

/// Un intervalle de temps, en cycles. Il contient `begin`, mais pas `end` : deux intervalles qui se suivent n'ont aucun instant en commun.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Span {
    pub begin: Fraction,
    pub end: Fraction,
}

impl Span {
    pub fn new(begin: Fraction, end: Fraction) -> Self {
        Self { begin, end }
    }

    /// Un cycle entier. Le premier est le numéro 0.
    pub fn cycle(number: i64) -> Self {
        Self::new(number.into(), Fraction::from(number) + Fraction::ONE)
    }

    pub fn duration(self) -> Fraction {
        self.end - self.begin
    }

    /// La partie commune, ou `None` s'il n'y en a pas.
    pub fn intersection(self, other: Self) -> Option<Self> {
        let common = Self::new(self.begin.max(other.begin), self.end.min(other.end));
        (common.begin < common.end).then_some(common)
    }

    /// Le même intervalle, coupé à chaque début de cycle.
    fn split_cycles(self) -> impl Iterator<Item = Self> {
        let mut begin = self.begin;
        std::iter::from_fn(move || {
            let piece = Self::new(begin, self.end.min(Span::cycle(begin.floor()).end));
            begin = piece.end;
            (piece.begin < piece.end).then_some(piece)
        })
    }

    fn map(self, change: impl Fn(Fraction) -> Fraction) -> Self {
        Self::new(change(self.begin), change(self.end))
    }
}

/// Quelque chose à jouer.
#[derive(Debug, Clone, PartialEq)]
pub struct Event<T> {
    /// La durée complète de l'événement.
    pub whole: Span,
    /// Ce qui en tombe dans l'intervalle demandé. Une longue note à cheval sur deux demandes arrive deux fois, avec le même `whole`.
    pub part: Span,
    pub value: T,
}

impl<T> Event<T> {
    /// Cette partie contient-elle le départ de l'événement ? Une note ne se déclenche que dans ce cas, sinon elle partirait plusieurs fois.
    pub fn has_onset(&self) -> bool {
        self.whole.begin == self.part.begin
    }

    fn map_time(self, change: impl Fn(Fraction) -> Fraction) -> Self {
        Self { whole: self.whole.map(&change), part: self.part.map(&change), value: self.value }
    }
}

type Query<T> = dyn Fn(Span) -> Vec<Event<T>> + Send + Sync;

/// Un motif : on lui donne un intervalle de temps, il rend ce qui s'y joue.
///
/// C'est l'équivalent d'un fragment shader, qui reçoit une position et rend une couleur. Il ne retient rien d'une demande à l'autre : on peut
/// sauter au milieu du morceau, ou reposer la même question.
///
/// Transformer un motif ne recopie aucune note : le nouveau interroge l'ancien, avec un temps modifié. Le cloner ne coûte presque rien.
pub struct Pattern<T> {
    query: Arc<Query<T>>,
}

impl<T: 'static> Pattern<T> {
    /// `query` reçoit toujours un intervalle qui tient dans un seul cycle : `begin.floor()` en donne le numéro.
    pub fn new(query: impl Fn(Span) -> Vec<Event<T>> + Send + Sync + 'static) -> Self {
        Self { query: Arc::new(query) }
    }

    /// Les événements de cet intervalle, sans ordre garanti.
    pub fn query(&self, span: Span) -> Vec<Event<T>> {
        span.split_cycles().flat_map(|piece| (self.query)(piece)).collect()
    }

    /// Rien, tout le temps.
    pub fn silence() -> Self {
        Self::new(|_| Vec::new())
    }

    /// Plusieurs motifs en même temps.
    pub fn stack(patterns: Vec<Self>) -> Self {
        Self::new(move |span| patterns.iter().flat_map(|pattern| pattern.query(span)).collect())
    }

    /// Plusieurs motifs l'un après l'autre, dans un seul cycle. Chacun a un poids : avec 3 et 1, le premier prend les trois quarts du cycle.
    ///
    /// Au cycle suivant, chaque motif joue lui aussi son cycle suivant.
    pub fn sequence(steps: Vec<(Fraction, Self)>) -> Self {
        let total = steps.iter().fold(Fraction::ZERO, |total, (weight, _)| total + *weight);
        if total <= Fraction::ZERO {
            return Self::silence();
        }

        // La place de chaque motif dans un cycle, calculée une fois pour toutes.
        let mut begin = Fraction::ZERO;
        let mut slots = Vec::with_capacity(steps.len());
        for (weight, pattern) in steps {
            let end = begin + weight / total;
            slots.push((Span::new(begin, end), pattern));
            begin = end;
        }

        Self::new(move |span| {
            let cycle = Fraction::from(span.begin.floor());
            let mut events = Vec::new();
            for (slot, pattern) in &slots {
                let place = slot.map(|time| time + cycle);
                let Some(wanted) = span.intersection(place) else { continue };

                // Du temps du cycle à celui du motif, qui croit occuper un cycle entier, puis l'inverse pour ses événements.
                let inner = wanted.map(|time| cycle + (time - place.begin) / place.duration());
                events.extend(pattern.query(inner).into_iter().map(|event| event.map_time(|time| place.begin + (time - cycle) * place.duration())));
            }
            events
        })
    }

    /// Un motif par cycle, à tour de rôle. Un poids de 2 fait durer un motif deux cycles.
    pub fn alternate(steps: Vec<(Fraction, Self)>) -> Self {
        let total = steps.iter().fold(Fraction::ZERO, |total, (weight, _)| total + *weight);
        if total <= Fraction::ZERO {
            return Self::silence();
        }
        Self::sequence(steps).fast(Fraction::ONE / total)
    }

    /// `factor` fois plus vite, ou plus lentement s'il est plus petit que 1. Zéro et les nombres négatifs donnent un silence.
    pub fn fast(self, factor: Fraction) -> Self {
        if factor <= Fraction::ZERO {
            return Self::silence();
        }
        Self::new(move |span| self.query(span.map(|time| time * factor)).into_iter().map(|event| event.map_time(|time| time / factor)).collect())
    }

    /// Comme [`fast`](Self::fast), avec une vitesse qui peut changer au fil du morceau.
    pub fn fast_by(self, factor: Pattern<Fraction>) -> Self {
        factor.map(move |factor| self.clone().fast(factor)).flatten()
    }

    /// Décale tout : `offset` cycles plus tard, ou plus tôt s'il est négatif.
    pub fn late(self, offset: Fraction) -> Self {
        Self::new(move |span| self.query(span.map(|time| time - offset)).into_iter().map(|event| event.map_time(|time| time + offset)).collect())
    }

    /// Joue chaque cycle à l'envers.
    pub fn rev(self) -> Self {
        Self::new(move |span| {
            // Le miroir échange aussi le début et la fin.
            let cycle = Span::cycle(span.begin.floor());
            let mirror = |span: Span| Span::new(cycle.begin + cycle.end - span.end, cycle.begin + cycle.end - span.begin);
            self.query(mirror(span)).into_iter().map(|event| Event { whole: mirror(event.whole), part: mirror(event.part), value: event.value }).collect()
        })
    }

    /// Transforme chaque valeur, sans toucher au temps.
    pub fn map<U: 'static>(self, change: impl Fn(T) -> U + Send + Sync + 'static) -> Pattern<U> {
        self.filter_map(move |value| Some(change(value)))
    }

    /// Transforme chaque valeur, et retire les événements qui donnent `None`.
    pub fn filter_map<U: 'static>(self, change: impl Fn(T) -> Option<U> + Send + Sync + 'static) -> Pattern<U> {
        Pattern::new(move |span| self.query(span).into_iter().filter_map(|event| Some(Event { whole: event.whole, part: event.part, value: change(event.value)? })).collect())
    }

    /// Un des motifs au hasard, tiré à chaque cycle. Une autre `seed` donne d'autres tirages : voir [`random`].
    pub fn choose(patterns: Vec<Self>, seed: u64) -> Self {
        if patterns.is_empty() {
            return Self::silence();
        }
        Self::new(move |span| {
            let index = (random(span.begin.floor().into(), seed) * patterns.len() as f64) as usize;
            patterns[index].query(span)
        })
    }

    /// Retire des événements au hasard. `amount` va de 0, où tous restent, à 1, où tous partent. Voir [`random`] pour `seed`.
    pub fn degrade(self, amount: f64, seed: u64) -> Self {
        // Le tirage dépend du départ de l'événement : une note coupée en deux par la demande reste, ou part, en entier.
        Self::new(move |span| self.query(span).into_iter().filter(|event| random(event.whole.begin, seed) >= amount).collect())
    }

    /// Réunit deux motifs : le rythme vient de celui-ci, et `join` reçoit la valeur des deux. C'est ainsi que Strudel ajoute un réglage à des notes.
    ///
    /// Quand l'autre change de valeur au milieu d'une note, elle arrive en plusieurs parties. Seule la première contient son départ : la note garde
    /// donc la valeur du moment où elle part. Si l'autre se tait, la note se tait aussi.
    pub fn combine<U: 'static, V: 'static>(self, other: Pattern<U>, join: impl Fn(&T, U) -> V + Send + Sync + 'static) -> Pattern<V> {
        Pattern::new(move |span| {
            let mut events = Vec::new();
            for event in self.query(span) {
                for setting in other.query(event.whole) {
                    if let Some(part) = setting.part.intersection(event.part) {
                        events.push(Event { whole: event.whole, part, value: join(&event.value, setting.value) });
                    }
                }
            }
            events
        })
    }

    /// Joue les valeurs de ce motif au rythme d'un autre : une note par `true`.
    pub fn with_rhythm(self, rhythm: Pattern<bool>) -> Self {
        rhythm.filter_map(|beat| beat.then_some(())).combine(self, |(), value| value)
    }

    /// Garde les notes qui partent pendant un `true`, et retire les autres.
    pub fn mask(self, mask: Pattern<bool>) -> Self
    where
        T: Clone,
    {
        self.combine(mask, |value, keep| keep.then(|| value.clone())).filter_map(|value| value)
    }

    /// Joue ce motif sur un rythme euclidien, dont les réglages peuvent changer. Voir [`euclid`].
    pub fn euclid(self, pulses: Pattern<Fraction>, steps: Pattern<Fraction>, rotation: Pattern<Fraction>) -> Self {
        let rhythm = |pulses: Fraction, steps: Fraction, rotation: Fraction| {
            let count = |number: Fraction| number.floor().clamp(0, 1024) as usize;
            let beats = euclid(count(pulses), count(steps), rotation.floor());
            Pattern::sequence(beats.into_iter().map(|beat| (Fraction::ONE, Pattern::pure(beat))).collect())
        };
        let rhythm = pulses.map(move |pulses| {
            let rotation = rotation.clone();
            steps.clone().map(move |steps| rotation.clone().map(move |rotation| rhythm(pulses, steps, rotation))).flatten()
        });
        self.with_rhythm(rhythm.flatten().flatten())
    }
}

impl<T: Clone + Send + Sync + 'static> Pattern<T> {
    /// La même valeur à chaque cycle.
    pub fn pure(value: T) -> Self {
        Self::new(move |span| vec![Event { whole: Span::cycle(span.begin.floor()), part: span, value: value.clone() }])
    }
}

impl<T: 'static> Pattern<Pattern<T>> {
    /// Un motif dont les valeurs sont des motifs : joue celui du moment. Sert aux réglages qui changent, comme la vitesse dans `bd*<2 4>`.
    pub fn flatten(self) -> Pattern<T> {
        Pattern::new(move |span| self.query(span).into_iter().flat_map(|outer| outer.value.query(outer.part)).collect())
    }
}

/// Un motif sans notes, qui a une valeur à chaque instant : une courbe, comme `sin(time)` dans un shader. `curve` reçoit le temps, en cycles.
///
/// Il sert à faire varier un réglage. Chaque note prend sa valeur au moment où elle part.
pub fn signal(curve: impl Fn(Fraction) -> f64 + Send + Sync + 'static) -> Pattern<f64> {
    Pattern::new(move |span| vec![Event { whole: span, part: span, value: curve(span.begin) }])
}

/// Un rythme euclidien : `pulses` coups répartis le plus également possible sur `steps` parts, comme 3 sur 8, très courant en électro.
///
/// `rotation` décale le rythme vers la droite, donc plus tard. Négative, elle le décale vers la gauche. Ce qui dépasse revient de l'autre côté.
///
/// C'est l'algorithme de Bjorklund. On part d'un groupe par coup et d'un groupe par silence. Tant qu'il reste plusieurs groupes en trop, on les
/// colle à la fin des premiers.
pub fn euclid(pulses: usize, steps: usize, rotation: i64) -> Vec<bool> {
    let pulses = pulses.min(steps);
    let mut heads = vec![vec![true]; pulses];
    let mut tails = vec![vec![false]; steps - pulses];

    while !heads.is_empty() && tails.len() > 1 {
        let paired = heads.len().min(tails.len());
        let rest = if heads.len() > paired { heads.split_off(paired) } else { tails.split_off(paired) };
        for (head, tail) in heads.iter_mut().zip(tails) {
            head.extend(tail);
        }
        tails = rest;
    }

    let mut rhythm: Vec<bool> = heads.into_iter().chain(tails).flatten().collect();
    if !rhythm.is_empty() {
        let shift = rotation.rem_euclid(rhythm.len() as i64) as usize;
        rhythm.rotate_right(shift);
    }
    rhythm
}

/// Un nombre au hasard, entre 0 compris et 1 non compris, qui ne dépend que de l'instant et de `seed`. Comme le bruit d'un shader : le même
/// passage du morceau donne toujours le même tirage.
///
/// Le mélange des bits est celui de SplitMix64, un générateur du domaine public.
pub fn random(time: Fraction, seed: u64) -> f64 {
    let mut bits = seed;
    for word in [time.numerator() as u64, time.denominator() as u64] {
        bits = (bits ^ word).wrapping_add(0x9E37_79B9_7F4A_7C15);
        bits = (bits ^ (bits >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        bits = (bits ^ (bits >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        bits ^= bits >> 31;
    }
    // Un `f64` garde 53 bits exacts.
    (bits >> 11) as f64 / (1u64 << 53) as f64
}

// Écrit à la main : `derive` demanderait que `T` soit lui aussi `Clone`.
impl<T> Clone for Pattern<T> {
    fn clone(&self) -> Self {
        Self { query: Arc::clone(&self.query) }
    }
}

impl<T> Debug for Pattern<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Pattern").finish_non_exhaustive()
    }
}
