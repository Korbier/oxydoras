//! Chaînage typé des structures Vulkan via `pNext`.
//!
//! Les structures du binding qui contiennent des pointeurs portent une durée de vie `'a` (via
//! `PhantomData<&'a ()>`) : les setters n'acceptent que des références `&'a T`, le compilateur garantit
//! donc que les données pointées vivent au moins aussi longtemps que la structure.
//!
//! `pNext` suit le même principe : `push_next(&'a mut T)` n'accepte que les structures `T` déclarées comme
//! extensions valides de la structure parente (`structextends` dans `vk.xml`), via le trait [`VkExtends`].

use std::ffi::c_void;
use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;

/// En-tête commun à toutes les structures Vulkan extensibles (`VkBaseOutStructure`).
#[repr(C)]
pub struct VkBaseOutStructure {
    pub s_type: VkInfoStructureType,
    pub p_next: *mut VkBaseOutStructure,
}

/// Structure Vulkan extensible (en-tête `sType` + `pNext`).
///
/// # Safety
/// À implémenter uniquement pour une structure `#[repr(C)]` dont les deux premiers champs sont
/// `s_type: VkInfoStructureType` puis `p_next` (pointeur), et dont le `p_next` n'est modifiable que via
/// `push_next` (champ non public).
pub unsafe trait VkTaggedStructure {}

/// `Self` peut être chaînée dans le `pNext` de `Parent`.
///
/// # Safety
/// `Self` doit figurer dans l'attribut `structextends` de `Parent` dans `vk.xml`.
pub unsafe trait VkExtends<Parent>: VkTaggedStructure {
    /// `Self` peut porter sa propre chaîne, à conserver quand on l'ajoute à `Parent`.
    ///
    /// Réservé aux structures qui ont un `push_next`. L'implémentation doit alors donner la même durée de vie à
    /// `Self` et à `Parent` : la structure n'est plus utilisable après l'ajout, donc sa chaîne ne peut pas être
    /// relue une fois périmée.
    const KEEPS_CHAIN: bool = false;
}

/// Insère `next` en tête de la chaîne `p_next` d'une structure parente, et renvoie la nouvelle valeur du
/// `p_next` parent.
///
/// Le `p_next` que `next` garde d'un ajout précédent peut viser une structure détruite depuis : il est écrasé
/// sans être lu, sauf si `KEEPS_CHAIN` garantit qu'il est encore valable.
pub(crate) fn chain_next<Parent, T: VkExtends<Parent>>(p_next: *const c_void, next: &mut T) -> *mut c_void {

    let next_base = next as *mut T as *mut VkBaseOutStructure;

    // SAFETY: `T: VkTaggedStructure` garantit l'en-tête `VkBaseOutStructure`. Avec `KEEPS_CHAIN`, les `p_next`
    // parcourus viennent de `push_next`, à partir de références encore vivantes.
    unsafe {
        let mut last = next_base;
        while T::KEEPS_CHAIN && !(*last).p_next.is_null() {
            last = (*last).p_next;
        }
        (*last).p_next = p_next as *mut VkBaseOutStructure;
    }
    next_base as *mut c_void

}

/// Déclare `VkTaggedStructure` pour des structures paramétrées par une durée de vie.
macro_rules! impl_tagged_structure {
    ($($ty:ident),+ $(,)?) => {
        $( unsafe impl $crate::binding::vk_chain::VkTaggedStructure for $ty<'_> {} )+
    };
}

/// Déclare que `$child` peut être chaînée dans le `pNext` de chacun des `$parent` (cf. `structextends`).
macro_rules! impl_extends {
    ($child:ident => $($parent:ident),+ $(,)?) => {
        $( unsafe impl<'a, 'b> $crate::binding::vk_chain::VkExtends<$parent<'a>> for $child<'b> {} )+
    };
}

pub(crate) use impl_extends;
pub(crate) use impl_tagged_structure;
