//! Affiche un triangle dans une fenêtre : `cargo run -p oxydoras-example --example 000_triangle_binding`
//!
//! Tout passe par le binding, sans les wrappers ni toolkit : chaque appel à Vulkan est visible. Pour écrire un programme, partir
//! plutôt de `001_triangle_toolkit`.
//!
//! Le dessin est celui du test `006_triangle.rs` d'`oxydoras-vulkan`, dont il reprend les outils (`tests/commun`). L'exemple ajoute la fenêtre, le swapchain et la boucle de rendu,
//! dans `fenetre.rs`. Il a besoin de Windows, seul système dont le binding sait créer les surfaces.

#[cfg(windows)]
#[path = "../../../oxydoras-vulkan/tests/commun/mod.rs"]
mod commun;
#[cfg(windows)]
mod fenetre;

#[cfg(windows)]
fn main() {
    fenetre::ouvrir();
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Cet exemple a besoin de Windows : le binding ne propose que VK_KHR_win32_surface.");
}
