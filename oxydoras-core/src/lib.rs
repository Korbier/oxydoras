//! Le moteur : tout ce qu'un jeu utilise, bâti sur `oxydoras_ext_vulkan::toolkit`.
//!
//! La documentation complète, avec les effets et leur fonctionnement, est dans `doc/oxydoras-core`.
//!
//! Il s'écrit morceau par morceau. Pour l'instant :
//!
//! - [`application`] : la fenêtre et la boucle de jeu. C'est par là qu'on commence ;
//! - [`asset`] : ce que le jeu envoie au GPU, désigné par des handles ;
//! - [`config`] : les réglages, lus dans un fichier TOML ;
//! - [`error`] : [`CoreError`](error::CoreError), l'erreur de toutes les fonctions du moteur ;
//! - [`frame_clock`] : l'horloge, qui fait avancer le jeu à la même vitesse partout ;
//! - [`game_state`] : la pile d'états du jeu, comme la partie et le menu pause ;
//! - [`gui`] : l'interface de débogage, avec Dear ImGui ;
//! - [`input`] : le clavier et la souris, tels que le jeu les voit pendant une frame ;
//! - [`mesh`] : la forme des objets, dont les formes de base comme le cube et la sphère ;
//! - [`render`] : ce que le jeu doit fournir pour dessiner ;
//! - [`scene`] : ce que contient le jeu, et les caméras qui le montrent ;
//! - [`stats`] : les mesures de temps, sur le CPU et sur le GPU.
//!
//! Les vecteurs et les matrices viennent de [`glam`], accessible par `oxydoras_core::glam` : un jeu a ainsi la même version que le moteur.

pub mod application;
pub mod asset;
pub mod config;
pub mod error;
pub mod frame_clock;
pub mod game_state;
pub mod gui;
pub mod input;
pub mod mesh;
pub mod render;
pub mod scene;
pub mod stats;

pub use glam;

// Les exemples de doc/oxydoras-core, compilés par `cargo test`.
#[cfg(doctest)]
mod documentation;
