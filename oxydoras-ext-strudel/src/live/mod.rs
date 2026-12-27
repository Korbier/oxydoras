//! La musique en direct, partagée entre trois threads :
//!
//! - le jeu change une piste ou un paramètre, avec [`Player`] ou [`Controls`] ;
//! - le [`Sequencer`] interroge les motifs un peu en avance, et envoie les notes dans une file sans verrou ;
//! - l'[`Engine`] prend ces notes et calcule le son, dans le thread de la carte son. Il n'attend jamais personne.
//!
//! C'est l'organisation d'un moteur de rendu : le CPU prépare des commandes un peu à l'avance, et le GPU les exécute.

mod controls;
#[cfg_attr(windows, path = "device.rs")]
#[cfg_attr(not(windows), path = "no_device.rs")]
mod device;
mod engine;
mod player;
mod sequencer;
mod watcher;

pub use controls::{Controls, TrackState};
pub use engine::Engine;
pub use player::Player;
pub use sequencer::Sequencer;
