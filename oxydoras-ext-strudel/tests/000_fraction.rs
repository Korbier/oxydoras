//! Exemple : compter le temps en fractions exactes.

use oxydoras_ext_strudel::Fraction;

#[test]
fn adds_without_rounding() {
    // En `f32`, dix fois un dixième ne font pas 1.
    assert_ne!((0..10).fold(0.0f32, |total, _| total + 0.1), 1.0);
    assert_eq!((0..10).fold(Fraction::ZERO, |total, _| total + Fraction::new(1, 10)), Fraction::ONE);
}

#[test]
fn is_always_reduced() {
    assert_eq!(Fraction::new(4, -8), Fraction::new(-1, 2));
    assert_eq!(Fraction::new(4, 8).to_string(), "1/2");
    assert_eq!(Fraction::new(8, 4).to_string(), "2");
}

#[test]
fn computes_and_compares() {
    let (half, third) = (Fraction::new(1, 2), Fraction::new(1, 3));
    assert_eq!(half + third, Fraction::new(5, 6));
    assert_eq!(half - third, Fraction::new(1, 6));
    assert_eq!(half * third, Fraction::new(1, 6));
    assert_eq!(half / third, Fraction::new(3, 2));
    assert!(third < half);
}

#[test]
fn finds_the_cycle() {
    assert_eq!(Fraction::new(7, 2).floor(), 3);
    assert_eq!(Fraction::from(3).floor(), 3);
    // Avant 0 aussi, l'arrondi va vers le bas.
    assert_eq!(Fraction::new(-1, 2).floor(), -1);
}

/// Trop grand pour `i64` : le résultat est arrondi, sans planter ni changer d'ordre de grandeur.
#[test]
fn rounds_instead_of_overflowing() {
    let tiny = Fraction::new(1, i64::MAX);
    let sum = Fraction::new(1, 3) + tiny;
    assert!((sum.to_f64() - 1.0 / 3.0).abs() < 1e-15);
    assert_eq!((tiny * tiny).to_f64(), 0.0);

    let huge = Fraction::from(i64::MAX);
    assert_eq!(huge + huge, huge);
    assert_eq!(Fraction::from(i64::MIN), Fraction::ZERO - huge);
}
