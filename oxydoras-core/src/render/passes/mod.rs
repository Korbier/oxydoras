//! Les passes fournies par le moteur, à ajouter à un [`RenderGraph`](crate::render::graph::RenderGraph).
//!
//! Aucune ne suppose quoi que ce soit du jeu : elles acceptent n'importe quel type partagé, et reçoivent à leur création les images à lire et à
//! écrire.

mod full_screen;

pub use full_screen::FullScreenPass;
