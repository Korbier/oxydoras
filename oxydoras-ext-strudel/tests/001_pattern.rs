//! Exemple : construire des motifs sans passer par le texte, et leur demander ce qui se joue.

use oxydoras_ext_strudel::pattern::{euclid, random};
use oxydoras_ext_strudel::{Event, Fraction, Pattern, Span};

fn pure(name: &'static str) -> Pattern<&'static str> {
    Pattern::pure(name)
}

fn equal_steps(names: &[&'static str]) -> Vec<(Fraction, Pattern<&'static str>)> {
    names.iter().map(|name| (Fraction::ONE, pure(name))).collect()
}

/// Les notes d'un cycle, avec leur départ, dans l'ordre.
fn onsets<T: Ord + 'static>(pattern: &Pattern<T>, cycle: i64) -> Vec<(Fraction, T)> {
    let mut onsets: Vec<_> = pattern.query(Span::cycle(cycle)).into_iter().filter(Event::has_onset).map(|event| (event.whole.begin, event.value)).collect();
    onsets.sort();
    onsets
}

#[test]
fn shares_a_cycle() {
    let pattern = Pattern::sequence(equal_steps(&["kick", "snare"]));
    assert_eq!(onsets(&pattern, 0), [(Fraction::ZERO, "kick"), (Fraction::new(1, 2), "snare")]);

    // Trois fois plus long : la caisse claire n'a plus que le dernier quart.
    let pattern = Pattern::sequence(vec![(3.into(), pure("kick")), (1.into(), pure("snare"))]);
    assert_eq!(onsets(&pattern, 0), [(Fraction::ZERO, "kick"), (Fraction::new(3, 4), "snare")]);
}

#[test]
fn takes_turns() {
    let pattern = Pattern::alternate(equal_steps(&["a", "b"]));
    assert_eq!(onsets(&pattern, 0), [(0.into(), "a")]);
    assert_eq!(onsets(&pattern, 1), [(1.into(), "b")]);
    assert_eq!(onsets(&pattern, 1000), [(1000.into(), "a")]);
}

#[test]
fn plays_faster_and_together() {
    let pattern = Pattern::stack(vec![pure("kick"), pure("hat").fast(2.into())]);
    assert_eq!(onsets(&pattern, 0), [(Fraction::ZERO, "hat"), (Fraction::ZERO, "kick"), (Fraction::new(1, 2), "hat")]);
}

/// Le séquenceur demandera le morceau par petits bouts. Une note coupée en deux arrive deux fois, mais ne part qu'une fois.
#[test]
fn triggers_a_long_note_once() {
    let pattern = pure("pad");
    let (first, second) = (Span::new(Fraction::ZERO, Fraction::new(1, 3)), Span::new(Fraction::new(1, 3), Fraction::ONE));

    let events: Vec<_> = [first, second].into_iter().flat_map(|span| pattern.query(span)).collect();
    assert_eq!(events.len(), 2);
    assert!(events.iter().all(|event| event.whole == Span::cycle(0)));
    assert!(events[0].has_onset() && !events[1].has_onset());
}

/// Demander un cycle entier ou morceau par morceau donne les mêmes départs.
#[test]
fn does_not_depend_on_the_request() {
    let pattern = Pattern::sequence(equal_steps(&["a", "b", "c"])).fast(Fraction::new(5, 2)).degrade(0.3, 1);
    let mut whole: Vec<_> = pattern.query(Span::new(0.into(), 4.into())).into_iter().filter(Event::has_onset).map(|event| event.whole.begin).collect();

    let slice = |index| Span::new(Fraction::new(index, 7), Fraction::new(index + 1, 7));
    let mut pieces: Vec<_> = (0..4 * 7).flat_map(|index| pattern.query(slice(index))).filter(Event::has_onset).map(|event| event.whole.begin).collect();

    whole.sort();
    pieces.sort();
    assert!(!whole.is_empty());
    assert_eq!(whole, pieces);
}

#[test]
fn spreads_beats_evenly() {
    let show = |rhythm: Vec<bool>| rhythm.into_iter().map(|beat| if beat { 'x' } else { '.' }).collect::<String>();
    assert_eq!(show(euclid(3, 8, 0)), "x..x..x.");
    assert_eq!(show(euclid(5, 8, 0)), "x.xx.xx.");
    assert_eq!(show(euclid(4, 16, 0)), "x...x...x...x...");
    assert_eq!(show(euclid(3, 8, 2)), "x.x..x..");
    // Les cas limites ne plantent pas.
    assert_eq!(show(euclid(0, 4, 1)), "....");
    assert_eq!(show(euclid(9, 4, 0)), "xxxx");
    assert_eq!(show(euclid(3, 0, 5)), "");
}

/// Le hasard se rejoue à l'identique, mais change à chaque cycle et à chaque `seed`.
#[test]
fn draws_the_same_numbers_again() {
    let draws: Vec<f64> = (0..10_000).map(|cycle| random(cycle.into(), 1)).collect();
    assert_eq!(draws[42], random(42.into(), 1));
    assert_ne!(draws[42], random(42.into(), 2));
    assert!(draws.iter().all(|draw| (0.0..1.0).contains(draw)));

    let average = draws.iter().sum::<f64>() / draws.len() as f64;
    assert!((average - 0.5).abs() < 0.02, "moyenne : {average}");
}
