//! Affiche un triangle dans une fenêtre : `cargo run -p oxydoras-vulkan --example triangle`
//!
//! Le dessin est celui du test `006_triangle.rs`. L'exemple ajoute la fenêtre, le swapchain et la boucle de rendu,
//! dans `fenetre.rs`. Il a besoin de Windows, seul système dont le binding sait créer les surfaces.

#[cfg(windows)]
#[path = "../../tests/commun/mod.rs"]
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
