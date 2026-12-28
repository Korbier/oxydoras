//! Les passes fournies par le moteur, à ajouter à un [`RenderGraph`](crate::rendering::graph::RenderGraph).
//!
//! Aucune ne suppose quoi que ce soit du jeu : elles acceptent n'importe quel type partagé, et reçoivent à leur création les images à lire et à
//! écrire.
//!
//! Des effets sont déjà écrits : [`FullScreenPass::tone_mapping`], [`FullScreenPass::outline`], [`FullScreenPass::old_photo`], [`FullScreenPass::crt`] et
//! [`FullScreenPass::pixel_art`]. Avec [`FullScreenPass::new`], le jeu ajoute les siens.
//!
//! [`GuiPass`] dessine l'interface de débogage.

mod effects;
mod full_screen;
mod gui_pass;

pub use full_screen::FullScreenPass;
pub use gui_pass::GuiPass;
