//! La mini-notation : le texte entre guillemets de Strudel, qui décrit un motif.
//!
//! | Écriture | Effet |
//! | --- | --- |
//! | `bd sd` | L'un après l'autre : un cycle, partagé en parts égales |
//! | `~` ou `-` | Un silence |
//! | `[a b]` | Un groupe, qui tient dans une seule part |
//! | `<a b>` | Un seul par cycle, à tour de rôle |
//! | `a, b` | Les deux ensemble |
//! | `a \| b` | L'un des deux, tiré au hasard à chaque cycle |
//! | `a*4`, `a/2` | Plus vite, plus lentement. La vitesse peut changer : `a*<2 4>` |
//! | `a!3`, `a !` | Répété |
//! | `a@3`, `a _ _` | Plus long |
//! | `a(3,8)`, `a(3,8,2)` | Trois coups répartis sur huit parts, avec un décalage au choix |
//! | `a?`, `a?0.2` | Retiré au hasard, une fois sur deux ou selon le nombre donné |
//! | `bd:3` | Plusieurs valeurs dans une seule note |
//!
//! Manquent `{a b}%4`, que Strudel déconseille au profit de `<a b>*4`, et les intervalles `0 .. 7`. Ils donnent une erreur, comme toute faute.

mod node;
mod parser;

use std::error::Error;
use std::fmt::{Display, Formatter};
use crate::fraction::Fraction;
use crate::pattern::Pattern;

/// Une valeur de la mini-notation. Son sens dépend de qui la lit : `c2` est une note pour `note`, et un son pour `s`.
#[derive(Debug, Clone, PartialEq)]
pub enum Atom {
    Word(String),
    Number(Fraction),
    /// `bd:3` : un mot ou un nombre, puis d'autres.
    List(Vec<Atom>),
}

impl Display for Atom {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Word(word) => write!(f, "{word}"),
            Self::Number(number) => write!(f, "{}", number.to_f64()),
            Self::List(atoms) => {
                for (index, atom) in atoms.iter().enumerate() {
                    if index > 0 {
                        write!(f, ":")?;
                    }
                    write!(f, "{atom}")?;
                }
                Ok(())
            }
        }
    }
}

/// Une faute dans la mini-notation, et sa place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MiniError {
    pub reason: String,
    /// À partir de 1, comme dans un éditeur.
    pub line: usize,
    /// À partir de 1, en caractères.
    pub column: usize,
}

impl Display for MiniError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "ligne {}, colonne {} : {}", self.line, self.column, self.reason)
    }
}

impl Error for MiniError {}

/// Lit un texte en mini-notation. Un texte vide est un silence.
pub fn parse(text: &str) -> Result<Pattern<Atom>, MiniError> {
    Ok(parser::parse(text)?.into_pattern())
}
