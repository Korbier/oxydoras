//! Outils partagés par les tests : un contexte Vulkan prêt à l'emploi, surveillé par les validation layers.
//!
//! `instance.rs` et `device.rs` montrent la même initialisation, étape par étape et sans ces outils.

// Chaque fichier de `tests/` est un programme à part, qui n'utilise qu'une partie de ce module.
#![allow(dead_code, unused_imports)]

mod buffer;
mod contexte;
mod image;
mod validation;

pub use buffer::Buffer;
pub use contexte::Contexte;
pub use image::Image;

use oxydoras_vulkan::binding::vk_library::VkLibrary;
use oxydoras_vulkan::binding::vk_vulkan::VkVulkan;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::VkResult;

#[cfg(windows)]
const BIBLIOTHEQUE_VULKAN: &str = "vulkan-1.dll";
#[cfg(not(windows))]
const BIBLIOTHEQUE_VULKAN: &str = "libvulkan.so.1";

/// Charge la bibliothèque Vulkan du système et les fonctions du binding.
pub fn charger_vulkan() -> VkVulkan {
    let bibliotheque = VkLibrary::new(BIBLIOTHEQUE_VULKAN)
        .expect("installer le loader Vulkan, voir oxydoras-vulkan/tests/README.md");
    VkVulkan::new(bibliotheque).expect("une fonction du binding est absente du loader Vulkan")
}

/// Arrête le test si `resultat` n'est pas `VK_SUCCESS`, en indiquant la ligne de l'appel.
#[track_caller]
pub fn verifier(resultat: VkResult, action: &str) {
    assert_eq!(resultat, VkResult::VK_SUCCESS, "échec : {action}");
}
