//! Les fonctions de Vulkan, telles quelles : les wrappers en font une interface sûre.
//!
//! # Contrat commun
//!
//! Vulkan ne vérifie presque rien : un handle détruit ou d'un autre device mène à un comportement indéfini. Toute
//! fonction qui reçoit un handle ou une description est donc `unsafe`. Écrire `unsafe { ... }`, c'est garantir que :
//!
//! 1. Chaque handle est valide : créé, pas encore détruit, et nul seulement là où Vulkan l'accepte.
//! 2. Les handles d'un même appel viennent du même device, ou de la même instance, que la table de fonctions.
//! 3. Les adresses écrites à la main dans une structure visent des données valides pendant l'appel. Celles données par
//!    une référence le sont déjà : le compilateur s'en charge.
//! 4. Aucun autre thread n'utilise en même temps un objet que Vulkan demande de protéger (« externally synchronized »).
//! 5. Les autres règles de la page Vulkan de la fonction (« Valid Usage ») sont respectées. Les validation layers en
//!    vérifient la plupart pendant l'exécution.
//!
//! La section `# Safety` de chaque fonction ajoute ce qui lui est propre.

use std::ptr;
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;

pub mod constants;
pub mod vk_load_error;
pub mod vk_library;
pub mod vk_vulkan;
pub mod vk_allocator;
pub mod vk_chain;
pub mod vk_name;
pub mod vk_extension;

pub mod vk_vulkan_1_0;
pub mod vk_vulkan_1_1;
pub mod vk_vulkan_1_2;
pub mod vk_vulkan_1_3;
pub mod vk_vulkan_1_4;

mod vk_loader;
mod vk_device_fn;

/// Adresse de fonction renvoyée par `vkGetInstanceProcAddr` et `vkGetDeviceProcAddr`, sans son vrai type
/// (`PFN_vkVoidFunction`). `None` si la fonction n'existe pas.
pub type VkVoidResult = Option<unsafe extern "system" fn()>;

pub const fn make_api_version(variant: u32, major: u32, minor: u32, patch: u32) -> u32 {
    ((variant) << 29) | ((major) << 22) | ((minor) << 12) | (patch)
}

/// Lit une liste Vulkan : un premier appel donne le nombre d'éléments, un second remplit la liste.
///
/// Recommence si la liste s'est allongée entre les deux appels (`VK_INCOMPLETE`). Toute autre valeur que
/// `VK_SUCCESS` est renvoyée comme erreur.
pub fn two_step_call<T: Default + Clone>(f: impl Fn(&mut u32, *mut T) -> VkResult) -> Result<Vec<T>, VkResult> {
    loop {
        let mut count: u32 = u32::default();
        let result = f(&mut count, ptr::null_mut());
        if result != VkResult::VK_SUCCESS {
            return Err(result);
        }

        let mut data: Vec<T> = vec![T::default(); count as usize];
        match f(&mut count, data.as_mut_ptr()) {
            VkResult::VK_SUCCESS => {
                // Le second appel peut renvoyer moins d'éléments que prévu : la fin n'a pas été remplie.
                data.truncate(count as usize);
                return Ok(data);
            }
            VkResult::VK_INCOMPLETE => continue,
            error => return Err(error),
        }
    }
}

/// Comme `two_step_call`, pour les fonctions Vulkan qui ne renvoient rien et ne peuvent donc pas échouer.
pub fn two_step_call_void<T: Default + Clone>(f: impl Fn(&mut u32, *mut T)) -> Vec<T> {
    let mut count: u32 = u32::default();
    f(&mut count, ptr::null_mut());

    let mut data: Vec<T> = vec![T::default(); count as usize];
    f(&mut count, data.as_mut_ptr());
    data.truncate(count as usize);

    data
}
