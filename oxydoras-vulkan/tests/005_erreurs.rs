//! Exemple : les erreurs de Vulkan arrivent jusqu'à l'appelant.
//!
//! Un pilote échoue rarement sur demande : ici, de fausses fonctions jouent son rôle pour `two_step_call`.

mod commun;

use std::cell::Cell;

use commun::{Contexte, verifier};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkDescriptorType, VkImageLayout, VkResult};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_descriptor_pool_create_info::VkDescriptorPoolCreateInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_descriptor_set_allocate_info::VkDescriptorSetAllocateInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_descriptor_set_layout_create_info::VkDescriptorSetLayoutCreateInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_flags::VkDescriptorPoolCreateFlags;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use oxydoras_vulkan::binding::{two_step_call, two_step_call_void};

/// Se comporte comme une fonction Vulkan qui liste `source` : donne le nombre, ou remplit la liste.
fn lister(source: &[u32], count: &mut u32, data: *mut u32) -> VkResult {
    if data.is_null() {
        *count = source.len() as u32;
        return VkResult::VK_SUCCESS;
    }
    let ecrits = source.len().min(*count as usize);

    // SAFETY: `two_step_call` a réservé `count` éléments, et `ecrits` ne le dépasse pas.
    unsafe { std::ptr::copy_nonoverlapping(source.as_ptr(), data, ecrits) };
    *count = ecrits as u32;
    if ecrits < source.len() { VkResult::VK_INCOMPLETE } else { VkResult::VK_SUCCESS }
}

#[test]
fn lit_une_liste() {
    assert_eq!(two_step_call(|count, data| lister(&[1, 2, 3], count, data)), Ok(vec![1, 2, 3]));
    assert_eq!(two_step_call(|count, data| lister(&[], count, data)), Ok(vec![]));
}

#[test]
fn renvoie_l_erreur_du_premier_appel() {
    let appels = Cell::new(0);
    let resultat = two_step_call::<u32>(|_, _| {
        appels.set(appels.get() + 1);
        VkResult::VK_ERROR_SURFACE_LOST_KHR
    });
    assert_eq!(resultat, Err(VkResult::VK_ERROR_SURFACE_LOST_KHR));
    assert_eq!(appels.get(), 1, "inutile de demander la liste après un échec");
}

#[test]
fn renvoie_l_erreur_du_second_appel() {
    let resultat = two_step_call::<u32>(|count, data| if data.is_null() { lister(&[1, 2], count, data) } else { VkResult::VK_ERROR_OUT_OF_HOST_MEMORY });
    assert_eq!(resultat, Err(VkResult::VK_ERROR_OUT_OF_HOST_MEMORY));
}

#[test]
fn recommence_si_la_liste_s_allonge() {
    let appels = Cell::new(0);
    let resultat = two_step_call(|count, data| {
        appels.set(appels.get() + 1);

        // Un élément apparaît après le premier appel.
        let source: &[u32] = if appels.get() == 1 { &[1] } else { &[1, 2] };
        lister(source, count, data)
    });
    assert_eq!(resultat, Ok(vec![1, 2]));
    assert_eq!(appels.get(), 4);
}

#[test]
fn raccourcit_la_liste_si_elle_diminue() {
    let liste = |data: *mut u32| -> &[u32] { if data.is_null() { &[1, 2, 3] } else { &[1] } };
    assert_eq!(two_step_call(|count, data| lister(liste(data), count, data)), Ok(vec![1]));

    let resultat = two_step_call_void(|count, data| verifier(lister(liste(data), count, data), "liste"));
    assert_eq!(resultat, vec![1]);
}

#[test]
fn libere_un_descriptor_set() {
    let contexte = Contexte::new();
    let (vk, device) = (contexte.vulkan.v1_0(), &contexte.device);

    let mut layout = VkNonDispatchableHandle::null();
    let info = VkDescriptorSetLayoutCreateInfo::default();
    verifier(unsafe { vk.vk_create_descriptor_set_layout(device, &info, &mut layout) }, "vkCreateDescriptorSetLayout");

    // Sans ce flag, les sets ne se libèrent qu'avec leur pool.
    let info = VkDescriptorPoolCreateInfo::default().flags(VkDescriptorPoolCreateFlags::VK_DESCRIPTOR_POOL_CREATE_FREE_DESCRIPTOR_SET_BIT).max_sets(1);

    let mut pool = VkNonDispatchableHandle::null();
    verifier(unsafe { vk.vk_create_descriptor_pool(device, &info, &mut pool) }, "vkCreateDescriptorPool");

    // Le pool n'a qu'une place : le second tour ne passe que si le premier l'a rendue.
    let layouts = [layout];
    let info = VkDescriptorSetAllocateInfo::default().descriptor_pool(pool).set_layouts(&layouts);
    for _ in 0..2 {
        let mut sets = [VkNonDispatchableHandle::null()];
        verifier(unsafe { vk.vk_allocate_descriptor_sets(device, &info, &mut sets) }, "vkAllocateDescriptorSets");
        verifier(unsafe { vk.vk_free_descriptor_sets(device, pool, &sets) }, "vkFreeDescriptorSets");
    }

    unsafe {
        vk.vk_destroy_descriptor_pool(device, pool);
        vk.vk_destroy_descriptor_set_layout(device, layout);
    }
}

#[test]
fn donne_le_nom_des_erreurs() {
    assert_eq!(VkResult::VK_ERROR_DEVICE_LOST.to_string(), "VK_ERROR_DEVICE_LOST");
    assert_eq!(format!("{:?}", VkResult::VK_ERROR_DEVICE_LOST), "VK_ERROR_DEVICE_LOST");

    // Un pilote plus récent que le binding peut renvoyer un code inconnu : il reste au moins son numéro.
    assert_eq!(VkResult::from(-1234).to_string(), "VkResult(-1234)");

    // De même pour les constantes citées par les erreurs de toolkit.
    assert_eq!(VkImageLayout::VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL.to_string(), "VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL");
    assert_eq!(VkImageLayout(-1).to_string(), "VkImageLayout(-1)");
    assert_eq!(VkDescriptorType::VK_DESCRIPTOR_TYPE_SAMPLER.to_string(), "VK_DESCRIPTOR_TYPE_SAMPLER");
}
