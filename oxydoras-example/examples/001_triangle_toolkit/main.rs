//! Affiche un triangle dans une fenêtre, avec toolkit : `cargo run -p oxydoras-example --example 001_triangle_toolkit`
//!
//! À lire dans cet ordre :
//! 1. `fenetre.rs` ouvre la fenêtre et dit au rendu quand dessiner. Rien n'y concerne Vulkan.
//! 2. `rendu.rs` crée le `Context`, le swapchain et le pipeline, puis dessine les frames : `acquire`, `submit`, `present`.
//!
//! Il a besoin de Windows, seul système dont le binding sait créer les surfaces.

#[cfg(windows)]
mod fenetre;
#[cfg(windows)]
mod rendu;

#[cfg(windows)]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Le moteur et les validation layers parlent avec `tracing` : ceci affiche leurs messages dans la console.
    tracing_subscriber::fmt().init();
    fenetre::ouvrir()
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Cet exemple a besoin de Windows : le binding ne propose que VK_KHR_win32_surface.");
}
