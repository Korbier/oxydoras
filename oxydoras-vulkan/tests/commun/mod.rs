//! Outils partagés par les tests : un contexte Vulkan prêt à l'emploi, surveillé par les validation layers.
//!
//! `000_instance.rs` et `002_device.rs` montrent la même initialisation, étape par étape et sans ces outils.

// Chaque fichier de `tests/` est un programme à part, qui n'utilise qu'une partie de ce module.
#![allow(dead_code, unused_imports)]

mod buffer;
mod contexte;
mod image;
mod surface;
mod toolkit;
mod triangle;
mod validation;

pub use buffer::Buffer;
pub use contexte::Contexte;
pub use image::{Image, copier_image_vers_buffer};
pub use surface::{EXT_HEADLESS_SURFACE_NAME, creer_surface_sans_fenetre};
pub use toolkit::ContexteToolkit;
pub use triangle::Triangle;

use std::ffi::CStr;
use std::io::Write;

use oxydoras_vulkan::binding::vk_library::VkLibrary;
use oxydoras_vulkan::binding::vk_vulkan::VkVulkan;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::VkResult;

/// Charge la bibliothèque Vulkan du système et les fonctions du binding.
///
/// La variable d'environnement `OXYDORAS_VULKAN` donne le chemin d'une autre bibliothèque, pour essayer une autre
/// version de Vulkan. Elle ne sert qu'aux tests et à l'exemple.
pub fn charger_vulkan() -> VkVulkan {
    let bibliotheque = match std::env::var("OXYDORAS_VULKAN") {
        // SAFETY: celui qui lance les tests a choisi cette bibliothèque.
        Ok(chemin) => unsafe { VkLibrary::new(&chemin) },
        Err(_) => VkLibrary::system(),
    };
    let bibliotheque = bibliotheque.expect("installer le loader Vulkan, voir oxydoras-vulkan/tests/README.md");

    VkVulkan::new(bibliotheque).expect("une fonction du binding est absente du loader Vulkan")
}

/// Arrête le test si `resultat` n'est pas `VK_SUCCESS`, en indiquant la ligne de l'appel.
#[track_caller]
pub fn verifier(resultat: VkResult, action: &str) {
    assert_eq!(resultat, VkResult::VK_SUCCESS, "échec : {action}");
}

/// Indique si le pilote propose `extension`. Sinon, affiche que le test est ignoré : il doit alors s'arrêter.
///
/// Dans l'action GitHub (`CI`), le test échoue au contraire : lavapipe propose tout ce qu'il faut, et un test
/// ignoré sans que personne ne le voie ne protège plus rien.
pub fn extension_disponible(vulkan: &VkVulkan, extension: &CStr) -> bool {
    let extensions = vulkan.v1_0().vk_enumerate_instance_extension_properties().expect("liste des extensions");
    let disponible = extensions.iter().any(|propriete| propriete.name() == extension);
    if !disponible {
        let test = std::thread::current().name().unwrap_or("test").to_owned();
        let message = format!("{test} ignoré : ce pilote ne propose pas {}", extension.to_string_lossy());
        assert!(std::env::var_os("CI").is_none(), "{message}");

        // cargo cache ce qu'un test réussi écrit avec `eprintln!`, mais pas une écriture directe.
        let _ = writeln!(std::io::stderr(), "{message}");
    }
    disponible
}
