//! Le temps musical, en fractions exactes.

use std::cmp::Ordering;
use std::fmt::{Debug, Display, Formatter};
use std::ops::{Add, Div, Mul, Sub};

/// Une fraction exacte. L'unité de temps est le cycle : `1/2` est le milieu du premier.
///
/// Un tiers n'existe pas en `f32` : à force d'additions, deux pistes finiraient par se décaler.
///
/// Toujours réduite, avec un dénominateur positif : deux fractions égales ont donc les mêmes champs.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Fraction {
    numerator: i64,
    denominator: i64,
}

impl Fraction {
    pub const ZERO: Self = Self { numerator: 0, denominator: 1 };
    pub const ONE: Self = Self { numerator: 1, denominator: 1 };

    /// # Panics
    ///
    /// Si `denominator` vaut 0.
    pub fn new(numerator: i64, denominator: i64) -> Self {
        Self::reduce(numerator.into(), denominator.into())
    }

    /// La fraction la plus proche, au millionième près. Pour les nombres qui ne sont pas des instants, comme la valeur d'un paramètre.
    pub fn from_f64(value: f64) -> Self {
        const PRECISION: i64 = 1_000_000;
        Self::new((value * PRECISION as f64).round() as i64, PRECISION)
    }

    pub fn numerator(self) -> i64 {
        self.numerator
    }

    pub fn denominator(self) -> i64 {
        self.denominator
    }

    /// Le cycle qui contient cet instant. Arrondit vers le bas, même avant 0 : `-1/2` est dans le cycle -1.
    pub fn floor(self) -> i64 {
        self.numerator.div_euclid(self.denominator)
    }

    /// Pour quitter le temps musical, par exemple vers des secondes. Le résultat n'est plus exact.
    pub fn to_f64(self) -> f64 {
        self.numerator as f64 / self.denominator as f64
    }

    /// Les calculs passent par `i128`, où le produit de deux `i64` tient toujours.
    fn reduce(numerator: i128, denominator: i128) -> Self {
        assert!(denominator != 0, "une fraction ne peut pas avoir 0 pour dénominateur");

        let divisor = greatest_common_divisor(numerator.unsigned_abs(), denominator.unsigned_abs()) as i128 * denominator.signum();
        let (mut numerator, mut denominator) = (numerator / divisor, denominator / divisor);

        // Des divisions imbriquées très différentes peuvent dépasser `i64`. Mieux vaut alors arrondir, d'un écart inaudible, qu'arrêter la musique.
        let max = i128::from(i64::MAX);
        if numerator.abs() > max || denominator > max {
            while denominator > 1 && (numerator.abs() > max || denominator > max) {
                numerator /= 2;
                denominator /= 2;
            }
            return Self::reduce(numerator.clamp(-max, max), denominator);
        }

        Self { numerator: numerator as i64, denominator: denominator as i64 }
    }
}

/// L'algorithme d'Euclide.
fn greatest_common_divisor(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

impl From<i64> for Fraction {
    fn from(value: i64) -> Self {
        Self::reduce(value.into(), 1)
    }
}

impl Add for Fraction {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        let (a, b, c, d) = self.widen(other);
        Self::reduce(a * d + c * b, b * d)
    }
}

impl Sub for Fraction {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        let (a, b, c, d) = self.widen(other);
        Self::reduce(a * d - c * b, b * d)
    }
}

impl Mul for Fraction {
    type Output = Self;

    fn mul(self, other: Self) -> Self {
        let (a, b, c, d) = self.widen(other);
        Self::reduce(a * c, b * d)
    }
}

/// Panique si `other` vaut 0, comme la division des entiers.
impl Div for Fraction {
    type Output = Self;

    fn div(self, other: Self) -> Self {
        let (a, b, c, d) = self.widen(other);
        Self::reduce(a * d, b * c)
    }
}

impl Fraction {
    /// `self` = a/b et `other` = c/d.
    fn widen(self, other: Self) -> (i128, i128, i128, i128) {
        (self.numerator.into(), self.denominator.into(), other.numerator.into(), other.denominator.into())
    }
}

impl Ord for Fraction {
    fn cmp(&self, other: &Self) -> Ordering {
        let (a, b, c, d) = self.widen(*other);
        (a * d).cmp(&(c * b))
    }
}

impl PartialOrd for Fraction {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Display for Fraction {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        if self.denominator == 1 {
            write!(f, "{}", self.numerator)
        } else {
            write!(f, "{}/{}", self.numerator, self.denominator)
        }
    }
}

impl Debug for Fraction {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        Display::fmt(self, f)
    }
}
