//! Le moteur : tout ce qu'un jeu utilise, bâti sur `oxydoras_vulkan::toolkit`.
//!
//! Il s'écrit morceau par morceau. Pour l'instant :
//!
//! - [`config`] : les réglages, lus dans un fichier TOML ;
//! - [`error`] : [`CoreError`](error::CoreError), l'erreur de toutes les fonctions du moteur ;
//! - [`input`] : le clavier et la souris, tels que le jeu les voit pendant une frame.

pub mod config;
pub mod error;
pub mod input;
