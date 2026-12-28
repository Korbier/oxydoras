//! Affiche un triangle dans une fenêtre : `cargo run -p oxydoras-example --example 2000_triangle_binding`
//!
//! Tout passe par le binding, sans les wrappers ni toolkit : chaque appel à Vulkan est visible. Pour écrire un programme, partir
//! plutôt de `2001_triangle_toolkit`.
//!
//! Dans l'ordre de lecture :
//! 1. `context.rs` : l'instance, le device et sa queue ;
//! 2. `triangle.rs` : le pipeline, les sommets et le dessin, rangés dans les buffers de `buffer.rs` ;
//! 3. `window.rs` : la fenêtre, le swapchain et la boucle de rendu ;
//! 4. `validation.rs` : les messages des validation layers, affichés à la fermeture.
//!
//! Il a besoin de Windows, seul système dont le binding sait créer les surfaces.

#[cfg(windows)]
mod buffer;
#[cfg(windows)]
mod context;
#[cfg(windows)]
mod triangle;
#[cfg(windows)]
mod validation;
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
