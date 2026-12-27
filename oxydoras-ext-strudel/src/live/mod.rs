//! La musique calculée au fur et à mesure, partagée entre trois threads :
//!
//! - celui du jeu change une piste ou un paramètre, avec [`Controls`] ;
//! - celui du [`Sequencer`] interroge les motifs un peu en avance, et envoie les notes dans une file sans verrou ;
//! - celui de l'[`Engine`] prend ces notes et calcule le son. C'est le thread de la carte son : il n'attend jamais personne.
//!
//! C'est l'organisation d'un moteur de rendu : le CPU prépare des commandes un peu à l'avance, et le GPU les exécute.
//!
//! Rien ici ne crée de thread ni ne parle à la carte son : c'est le travail de `oxydoras_core::audio`.

mod controls;
mod engine;
mod sequencer;

pub use controls::{Controls, TrackState};
pub use engine::Engine;
pub use sequencer::Sequencer;
