//! Affiche un triangle dans une fenêtre, avec toolkit : `cargo run -p oxydoras-example --example 2001_triangle_toolkit`
//!
//! À lire dans cet ordre :
//! 1. `window.rs` ouvre la fenêtre et dit au rendu quand dessiner. Rien n'y concerne Vulkan.
//! 2. `renderer.rs` crée le `Context`, le swapchain et le pipeline, puis dessine les frames : `acquire`, `submit`, `present`.
//!
//! Il a besoin de Windows, seul système dont le binding sait créer les surfaces.

#[cfg(windows)]
mod window;
#[cfg(windows)]
mod renderer;

#[cfg(windows)]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Le moteur et les validation layers parlent avec `tracing` : ceci affiche leurs messages dans la console.
    tracing_subscriber::fmt().init();
    oxydoras_example::print_controls(&[&[("Bord de la fenêtre", "changer sa taille"), ("Croix de la fenêtre", "quitter")]]);
    window::open()
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Cet exemple a besoin de Windows : le binding ne propose que VK_KHR_win32_surface.");
}
