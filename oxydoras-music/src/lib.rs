//! La musique programmée : un texte décrit ce qui se joue, comme un shader décrit ce qui s'affiche.
//!
//! Le langage est celui de [Strudel](https://strudel.cc), dont ce crate lit une partie. Il est écrit d'après sa documentation, jamais d'après
//! son code, qui est sous AGPL. Le plan complet est dans `doc/feuille-de-route/16-musique.md`.
//!
//! Il s'écrit étape par étape. Pour l'instant, il sait lire un morceau, en calculer le son et l'écrire dans un fichier WAV, mais pas encore le jouer en direct :
//!
//! - [`fraction`] : le temps, sans erreur d'arrondi ;
//! - [`pattern`] : le motif, une fonction du temps qui rend des événements ;
//! - [`mini`] : la mini-notation, qui transforme `"bd [sd sd]"` en motif ;
//! - [`note`] : une note, son instrument et ses réglages ;
//! - [`synth`] : le calcul du son, des oscillateurs au mélange final ;
//! - [`param`] : les paramètres que le jeu change pendant la lecture ;
//! - [`song`] : le morceau, fait de plusieurs pistes et lu dans un fichier ;
//! - [`error`] : les fautes d'un morceau, et leur place ;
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
//! # Ok::<(), oxydoras_music::SyntaxError>(())
//! ```

pub mod error;
pub mod fraction;
mod language;
pub mod mini;
pub mod note;
pub mod param;
pub mod pattern;
pub mod song;
pub mod synth;
pub mod wav;

pub use error::{LoadError, Place, SyntaxError};
pub use fraction::Fraction;
pub use mini::Atom;
pub use note::{Control, Instrument, Note};
pub use param::Param;
pub use pattern::{Event, Pattern, Span};
pub use song::{Song, Track};
pub use wav::write_wav;
