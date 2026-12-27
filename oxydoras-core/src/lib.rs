//! Le moteur : tout ce qu'un jeu utilise, bâti sur `oxydoras_ext_vulkan::toolkit` pour l'image et sur `oxydoras_ext_strudel` pour la musique.
//!
//! La documentation complète, avec les effets et leur fonctionnement, est dans `doc/oxydoras-core`.
//!
//! Il s'écrit morceau par morceau. Chaque domaine a son module :
//!
//! - [`application`] : la fenêtre, la boucle et les états du jeu, ses réglages et ses mesures de temps. C'est par là qu'on commence ;
//! - [`input`] : le clavier et la souris, tels que le jeu les voit pendant une frame ;
//! - [`scene`] : ce que contient le jeu, et les caméras qui le montrent ;
//! - [`rendering`] : tout ce qui dessine, des formes et des textures jusqu'aux effets et aux panneaux de débogage ;
//! - [`audio`] : le son, pour l'instant la musique écrite en Strudel ;
//! - [`error`] : [`CoreError`](error::CoreError), l'erreur de toutes les fonctions du moteur.
//!
//! Les vecteurs et les matrices viennent de [`glam`], accessible par `oxydoras_core::glam` : un jeu a ainsi la même version que le moteur.

pub mod application;
pub mod audio;
pub mod error;
pub mod input;
pub mod rendering;
pub mod scene;

pub use glam;

// Les exemples de doc/oxydoras-core, compilés par `cargo test`.
#[cfg(doctest)]
mod documentation;
