//! La lecture d'un morceau écrit en Strudel.
//!
//! [`lexer`] découpe le texte en mots, et [`interpreter`] les exécute dans l'ordre. Il s'appuie sur [`functions`], les fonctions du langage.

mod functions;
mod interpreter;
mod lexer;
mod value;

pub(crate) use interpreter::run;
