//! La musique programmée : un texte décrit ce qui se joue, comme un shader décrit ce qui s'affiche.
//!
//! Le langage est celui de [Strudel](https://strudel.cc), dont ce crate lit une partie. Il est écrit d'après sa documentation, jamais d'après
//! son code, qui est sous AGPL. Le plan complet est dans `doc/feuille-de-route/16-musique.md`.
//!
//! Il s'écrit étape par étape. Pour l'instant, il sait calculer le son d'un morceau et l'écrire dans un fichier, mais pas encore le jouer :
//!
//! - [`fraction`] : le temps, sans erreur d'arrondi ;
//! - [`pattern`] : le motif, une fonction du temps qui rend des événements ;
//! - [`mini`] : la mini-notation, qui transforme `"bd [sd sd]"` en motif ;
//! - [`note`] : une note, son instrument et ses réglages ;
//! - [`synth`] : le calcul du son, des oscillateurs au mélange final ;
//! - [`song`] : le morceau, fait de plusieurs pistes ;
//! - [`wav`] : l'écriture du résultat dans un fichier.
//!
//! ```
//! use oxydoras_music::{Fraction, Span, mini};
//!
//! let rhythm = mini::parse("bd [sd sd]")?;
//! let events = rhythm.query(Span::cycle(0));
//!
//! assert_eq!(events.len(), 3);
//! assert_eq!(events[1].value.to_string(), "sd");
//! assert_eq!(events[1].whole.begin, Fraction::new(1, 2));
//! # Ok::<(), oxydoras_music::MiniError>(())
//! ```

pub mod fraction;
pub mod mini;
pub mod note;
pub mod pattern;
pub mod song;
pub mod synth;
pub mod wav;

pub use fraction::Fraction;
pub use mini::{Atom, MiniError};
pub use note::{Control, Instrument, Note};
pub use pattern::{Event, Pattern, Span};
pub use song::{Song, Track};
pub use wav::write_wav;
