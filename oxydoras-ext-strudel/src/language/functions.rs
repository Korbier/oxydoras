//! Les fonctions du langage. Pour en ajouter une : une branche dans [`call`] si elle s'écrit seule, ou dans [`call_method`] si elle suit un point.

use std::f64::consts::TAU;
use crate::error::{Place, SyntaxError};
use crate::fraction::Fraction;
use crate::language::value::{Argument, Value, Values};
use crate::mini::Atom;
use crate::note::{Control, Note};
use crate::param::Param;
use crate::pattern::{Pattern, random, signal};

/// La vitesse la plus grande que `fast` et `slow` acceptent, comme `*` et `/` dans la mini-notation.
const MAX_SPEED: i64 = 1024;
/// Pareil quand la vitesse est calculée, par exemple avec un paramètre. Plus bas, car on ne peut pas prévoir jusqu'où elle ira.
const MAX_COMPUTED_SPEED: i64 = 64;

/// Un nom sans parenthèses : les courbes, et `silence`.
pub(super) fn constant(name: &str) -> Option<Value> {
    // Les courbes vont de 0 à 1 en un cycle. `range` choisit d'autres limites, et `slow` les ralentit.
    let curve: fn(f64) -> f64 = match name {
        "sine" => |phase| 0.5 + 0.5 * (phase * TAU).sin(),
        "cosine" => |phase| 0.5 + 0.5 * (phase * TAU).cos(),
        "saw" => |phase| phase,
        "isaw" => |phase| 1.0 - phase,
        "tri" => |phase| 1.0 - (2.0 * phase - 1.0).abs(),
        "square" => |phase| if phase < 0.5 { 0.0 } else { 1.0 },
        "rand" => return Some(Value::computed(signal(|time| random(time, 0)).map(to_atom))),
        "silence" => return Some(Value::Notes(Pattern::silence())),
        _ => return None,
    };
    Some(Value::computed(signal(move |time| curve((time - time.floor().into()).to_f64())).map(to_atom)))
}

/// Une fonction qui s'écrit seule, comme `note("c2")`. `None` si elle n'existe pas.
pub(super) fn call(name: &str, place: Place, arguments: Vec<Argument>) -> Option<Result<Value, SyntaxError>> {
    let arguments = Arguments { name, place, values: arguments };
    if let Ok(control) = name.parse::<Control>() {
        return Some(notes(control, arguments));
    }
    Some(match name {
        "slider" => slider(arguments),
        "stack" => join(arguments, Pattern::stack, Pattern::stack),
        "cat" | "slowcat" => join(arguments, |patterns| Pattern::alternate(equal_weights(patterns)), |patterns| Pattern::alternate(equal_weights(patterns))),
        "seq" | "sequence" | "fastcat" => join(arguments, |patterns| Pattern::sequence(equal_weights(patterns)), |patterns| Pattern::sequence(equal_weights(patterns))),
        _ => return None,
    })
}

/// Une fonction qui suit un point, comme `.lpf(400)`. `None` si elle n'existe pas.
pub(super) fn call_method(receiver: Value, name: &str, place: Place, arguments: Vec<Argument>) -> Option<Result<Value, SyntaxError>> {
    let arguments = Arguments { name, place, values: arguments };

    if let Ok(control) = name.parse::<Control>() {
        return Some(match receiver {
            Value::Notes(notes) => arguments.one().and_then(|values| Ok(Value::Notes(notes.with(control, values.into_setting(control)?)))),
            // `"c2 e2".note()`
            receiver => arguments.none().and_then(|()| Ok(Value::Notes(Pattern::notes(control, Argument { value: receiver, place, density: 1.0 }.into_setting(control)?)))),
        });
    }

    let receiver = match change_time(name, arguments) {
        Ok(change) => {
            return Some(change.map(|change| match receiver {
                Value::Notes(notes) => Value::Notes(change.apply(notes)),
                // Changer le temps ne change pas les valeurs : elles restent vérifiables.
                receiver => {
                    let values = receiver.into_values().expect("tout, sauf des notes, est un motif");
                    Value::Values(Values { pattern: change.apply(values.pattern), atoms: values.atoms })
                }
            }));
        }
        Err(arguments) => (receiver, arguments),
    };

    let (receiver, arguments) = receiver;
    let operation: fn(Fraction, Fraction) -> Fraction = match name {
        "add" => |a, b| a + b,
        "sub" => |a, b| a - b,
        "mul" => |a, b| a * b,
        // Une division par zéro au milieu d'un morceau ne doit pas l'arrêter.
        "div" => |a, b| if b == Fraction::ZERO { a } else { a / b },
        "range" => return Some(range(receiver, place, arguments)),
        _ => return None,
    };
    Some(arguments.one().and_then(|other| {
        let (left, right) = (Argument { value: receiver, place, density: 1.0 }.into_numbers()?, other.into_numbers()?);
        Ok(Value::computed(left.combine(right, move |a, b| Atom::Number(operation(*a, b)))))
    }))
}

/// Le nombre de notes d'un cycle après cet appel, à peu près. `receiver` est celui de ce qui précède le point.
pub(super) fn density(name: &str, receiver: f64, arguments: &[Argument]) -> f64 {
    let max = MAX_SPEED as f64;
    // Le plus grand effet d'un réglage. Quand sa valeur est calculée, on prévoit le pire.
    let largest = |effect: fn(f64) -> f64| arguments.last().and_then(Argument::known_numbers).map_or(MAX_COMPUTED_SPEED as f64, |numbers| numbers.into_iter().map(effect).fold(1.0, f64::max).min(max));

    let settings: f64 = arguments.iter().map(|argument| argument.density).sum();
    match name {
        "fast" => receiver * largest(|factor| factor) + settings,
        // `slow(0.5)` accélère.
        "slow" => receiver * largest(|factor| 1.0 / factor) + settings,
        "euclid" | "euclidRot" => receiver + max + settings,
        _ => receiver + settings,
    }
}

/// Les arguments reçus, avec de quoi se plaindre s'il n'y en a pas le bon nombre.
struct Arguments<'a> {
    name: &'a str,
    place: Place,
    values: Vec<Argument>,
}

impl Arguments<'_> {
    fn none(self) -> Result<(), SyntaxError> {
        self.exactly::<0>("rien entre ses parenthèses").map(|_| ())
    }

    fn one(self) -> Result<Argument, SyntaxError> {
        self.exactly::<1>("une seule valeur").map(|[value]| value)
    }

    fn exactly<const COUNT: usize>(self, expected: &str) -> Result<[Argument; COUNT], SyntaxError> {
        let count = self.values.len();
        self.values.try_into().map_err(|_| SyntaxError::new(self.place, format!("`{}` attend {expected}, et en reçoit {count}", self.name)))
    }
}

fn notes(control: Control, arguments: Arguments) -> Result<Value, SyntaxError> {
    Ok(Value::Notes(Pattern::notes(control, arguments.one()?.into_setting(control)?)))
}

/// `slider(valeur, minimum, maximum)`. Un quatrième nombre, le pas du curseur, ne sert que sur le site.
fn slider(arguments: Arguments) -> Result<Value, SyntaxError> {
    let place = arguments.place;
    if arguments.values.is_empty() || arguments.values.len() > 4 {
        return Err(SyntaxError::new(place, "`slider` attend une valeur, un minimum et un maximum"));
    }
    let numbers = arguments.values.into_iter().map(|argument| Ok(argument.into_number()?.to_f64() as f32)).collect::<Result<Vec<f32>, SyntaxError>>()?;
    let at = |index: usize, default| numbers.get(index).copied().unwrap_or(default);

    let (value, min, max) = (numbers[0], at(1, 0.0), at(2, 1.0));
    if min > max {
        return Err(SyntaxError::new(place, "le minimum de `slider` est plus grand que son maximum"));
    }
    Ok(Value::Slider(Param::new("", value, min, max)))
}

/// Réunit plusieurs motifs du même genre : tous des notes, ou aucun.
fn join(arguments: Arguments, join_notes: fn(Vec<Pattern<Note>>) -> Pattern<Note>, join_values: fn(Vec<Pattern<Atom>>) -> Pattern<Atom>) -> Result<Value, SyntaxError> {
    if arguments.values.iter().any(|argument| matches!(argument.value, Value::Notes(_))) {
        let to_notes = |argument: Argument| match argument.value {
            Value::Notes(notes) => Ok(notes),
            other => Err(SyntaxError::new(argument.place, format!("il faut des notes, comme les autres, et non {}", other.kind()))),
        };
        return Ok(Value::Notes(join_notes(arguments.values.into_iter().map(to_notes).collect::<Result<_, _>>()?)));
    }

    let mut atoms = Vec::new();
    let mut patterns = Vec::new();
    for argument in arguments.values {
        let values = argument.into_values()?;
        atoms.extend(values.atoms);
        patterns.push(values.pattern);
    }
    Ok(Value::Values(Values { pattern: join_values(patterns), atoms }))
}

fn equal_weights<T>(patterns: Vec<Pattern<T>>) -> Vec<(Fraction, Pattern<T>)> {
    patterns.into_iter().map(|pattern| (Fraction::ONE, pattern)).collect()
}

/// Ce qui change le temps marche pareil sur des notes et sur des valeurs.
enum TimeChange {
    Fast(Pattern<Fraction>),
    Late(Fraction),
    Reverse,
    Degrade(f64, u64),
    Euclid([Pattern<Fraction>; 3]),
    Rhythm(Pattern<bool>),
    Mask(Pattern<bool>),
}

impl TimeChange {
    fn apply<T: Clone + 'static>(self, pattern: Pattern<T>) -> Pattern<T> {
        match self {
            Self::Fast(factor) => pattern.fast_by(factor),
            Self::Late(offset) => pattern.late(offset),
            Self::Reverse => pattern.rev(),
            Self::Degrade(amount, seed) => pattern.degrade(amount, seed),
            Self::Euclid([pulses, steps, rotation]) => pattern.euclid(pulses, steps, rotation),
            Self::Rhythm(rhythm) => pattern.with_rhythm(rhythm),
            Self::Mask(mask) => pattern.mask(mask),
        }
    }
}

/// Rend les arguments, intacts, si ce n'est pas une fonction du temps.
fn change_time<'a>(name: &str, arguments: Arguments<'a>) -> Result<Result<TimeChange, SyntaxError>, Arguments<'a>> {
    // Ramène la vitesse dans ses limites : au moins zéro, qui donne un silence, et sinon ni trop lente ni trop rapide.
    let speed = |argument: Argument| {
        let max = Fraction::from(if argument.known_numbers().is_some() { MAX_SPEED } else { MAX_COMPUTED_SPEED });
        Ok(argument.into_numbers()?.map(move |factor| if factor <= Fraction::ZERO { Fraction::ZERO } else { factor.clamp(Fraction::ONE / max, max) }))
    };
    // Chaque `degrade` du morceau a son propre tirage, fixé par sa place dans le fichier.
    let seed = (arguments.place.line as u64) << 32 | arguments.place.column as u64;

    Ok(match name {
        "fast" => arguments.one().and_then(speed).map(TimeChange::Fast),
        "slow" => arguments.one().and_then(speed).map(|factor| TimeChange::Fast(factor.map(|factor| if factor == Fraction::ZERO { factor } else { Fraction::ONE / factor }))),
        "late" => arguments.one().and_then(Argument::into_number).map(TimeChange::Late),
        "early" => arguments.one().and_then(Argument::into_number).map(|offset| TimeChange::Late(Fraction::ZERO - offset)),
        "rev" => arguments.none().map(|()| TimeChange::Reverse),
        "degrade" => arguments.none().map(|()| TimeChange::Degrade(0.5, seed)),
        "degradeBy" => arguments.one().and_then(Argument::into_number).map(|amount| TimeChange::Degrade(amount.to_f64(), seed)),
        "euclid" => arguments.exactly("deux nombres").and_then(|[pulses, steps]| Ok(TimeChange::Euclid([pulses.into_numbers()?, steps.into_numbers()?, Pattern::pure(Fraction::ZERO)]))),
        "euclidRot" => arguments.exactly("trois nombres").and_then(|[pulses, steps, rotation]| Ok(TimeChange::Euclid([pulses.into_numbers()?, steps.into_numbers()?, rotation.into_numbers()?]))),
        "struct" => arguments.one().and_then(Argument::into_beats).map(TimeChange::Rhythm),
        "mask" => arguments.one().and_then(Argument::into_beats).map(TimeChange::Mask),
        _ => return Err(arguments),
    })
}

/// Étire ce qui va de 0 à 1 pour aller de `min` à `max`.
fn range(receiver: Value, place: Place, arguments: Arguments) -> Result<Value, SyntaxError> {
    let [min, max] = arguments.exactly("un minimum et un maximum")?;
    let position = Argument { value: receiver, place, density: 1.0 }.into_numbers()?;
    let bounds = min.into_numbers()?.combine(max.into_numbers()?, |min, max| (*min, max));
    Ok(Value::computed(position.combine(bounds, |position, (min, max)| Atom::Number(min + *position * (max - min)))))
}

fn to_atom(value: f64) -> Atom {
    Atom::Number(Fraction::from_f64(value))
}
