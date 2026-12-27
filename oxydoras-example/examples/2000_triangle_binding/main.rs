//! Affiche un triangle dans une fenêtre : `cargo run -p oxydoras-example --example 2000_triangle_binding`
//!
//! Tout passe par le binding, sans les wrappers ni toolkit : chaque appel à Vulkan est visible. Pour écrire un programme, partir
//! plutôt de `2001_triangle_toolkit`.
//!
//! Le dessin est celui du test `006_triangle.rs` d'`oxydoras-ext-vulkan`, dont il reprend les outils (`tests/common`). L'exemple ajoute la fenêtre, le swapchain et la boucle de rendu,
//! dans `window.rs`. Il a besoin de Windows, seul système dont le binding sait créer les surfaces.

#[cfg(windows)]
#[path = "../../../oxydoras-ext-vulkan/tests/common/mod.rs"]
mod common;
#[cfg(windows)]
mod window;

#[cfg(windows)]
fn main() {
    oxydoras_example::print_controls(&[&[("Bord de la fenêtre", "changer sa taille"), ("Croix de la fenêtre", "quitter")]]);
    window::open();
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Cet exemple a besoin de Windows : le binding ne propose que VK_KHR_win32_surface.");
}
