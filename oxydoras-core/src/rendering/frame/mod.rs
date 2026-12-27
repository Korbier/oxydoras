//! Une frame : l'image de la fenêtre à remplir, et la mémoire qui ne sert que le temps de la dessiner.

mod frame_arena;
pub(super) mod frame_storage;
mod presenter;

pub use frame_arena::FrameArena;
pub use frame_storage::FrameSlice;
pub use presenter::{Presenter, PresenterDescription};
