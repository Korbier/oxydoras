//! Exemple : les erreurs de Vulkan arrivent jusqu'à l'appelant.
//!
//! Un pilote échoue rarement sur demande : ici, de fausses fonctions jouent son rôle pour `two_step_call`.

mod common;

use std::cell::Cell;

use common::{TestContext, check};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkDescriptorType, VkImageLayout, VkResult};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_descriptor_pool_create_info::VkDescriptorPoolCreateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_descriptor_set_allocate_info::VkDescriptorSetAllocateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_descriptor_set_layout_create_info::VkDescriptorSetLayoutCreateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_flags::VkDescriptorPoolCreateFlags;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use oxydoras_ext_vulkan::binding::{two_step_call, two_step_call_void};

/// Se comporte comme une fonction Vulkan qui liste `source` : donne le nombre, ou remplit la liste.
fn list_items(source: &[u32], count: &mut u32, data: *mut u32) -> VkResult {
    if data.is_null() {
        *count = source.len() as u32;
        return VkResult::VK_SUCCESS;
    }
    let written = source.len().min(*count as usize);

    // SAFETY: `two_step_call` a réservé `count` éléments, et `written` ne le dépasse pas.
    unsafe { std::ptr::copy_nonoverlapping(source.as_ptr(), data, written) };
    *count = written as u32;
    if written < source.len() { VkResult::VK_INCOMPLETE } else { VkResult::VK_SUCCESS }
}

#[test]
fn reads_a_list() {
    assert_eq!(two_step_call(|count, data| list_items(&[1, 2, 3], count, data)), Ok(vec![1, 2, 3]));
    assert_eq!(two_step_call(|count, data| list_items(&[], count, data)), Ok(vec![]));
}

#[test]
fn returns_the_error_of_the_first_call() {
    let calls = Cell::new(0);
    let result = two_step_call::<u32>(|_, _| {
        calls.set(calls.get() + 1);
        VkResult::VK_ERROR_SURFACE_LOST_KHR
    });
    assert_eq!(result, Err(VkResult::VK_ERROR_SURFACE_LOST_KHR));
    assert_eq!(calls.get(), 1, "inutile de demander la liste après un échec");
}

#[test]
fn returns_the_error_of_the_second_call() {
    let result = two_step_call::<u32>(|count, data| if data.is_null() { list_items(&[1, 2], count, data) } else { VkResult::VK_ERROR_OUT_OF_HOST_MEMORY });
    assert_eq!(result, Err(VkResult::VK_ERROR_OUT_OF_HOST_MEMORY));
}

#[test]
fn retries_if_the_list_grows() {
    let calls = Cell::new(0);
    let result = two_step_call(|count, data| {
        calls.set(calls.get() + 1);

        // Un élément apparaît après le premier appel.
        let source: &[u32] = if calls.get() == 1 { &[1] } else { &[1, 2] };
        list_items(source, count, data)
    });
    assert_eq!(result, Ok(vec![1, 2]));
    assert_eq!(calls.get(), 4);
}

#[test]
fn shortens_the_list_if_it_shrinks() {
    let list = |data: *mut u32| -> &[u32] { if data.is_null() { &[1, 2, 3] } else { &[1] } };
    assert_eq!(two_step_call(|count, data| list_items(list(data), count, data)), Ok(vec![1]));

    let result = two_step_call_void(|count, data| check(list_items(list(data), count, data), "liste"));
    assert_eq!(result, vec![1]);
}

#[test]
fn frees_a_descriptor_set() {
    let context = TestContext::new();
    let (vk, device) = (context.vulkan.v1_0(), &context.device);

    let mut layout = VkNonDispatchableHandle::null();
    let info = VkDescriptorSetLayoutCreateInfo::default();
    check(unsafe { vk.vk_create_descriptor_set_layout(device, &info, &mut layout) }, "vkCreateDescriptorSetLayout");

    // Sans ce flag, les sets ne se libèrent qu'avec leur pool.
    let info = VkDescriptorPoolCreateInfo::default().flags(VkDescriptorPoolCreateFlags::VK_DESCRIPTOR_POOL_CREATE_FREE_DESCRIPTOR_SET_BIT).max_sets(1);

    let mut pool = VkNonDispatchableHandle::null();
    check(unsafe { vk.vk_create_descriptor_pool(device, &info, &mut pool) }, "vkCreateDescriptorPool");

    // Le pool n'a qu'une place : le second tour ne passe que si le premier l'a rendue.
    let layouts = [layout];
    let info = VkDescriptorSetAllocateInfo::default().descriptor_pool(pool).set_layouts(&layouts);
    for _ in 0..2 {
        let mut sets = [VkNonDispatchableHandle::null()];
        check(unsafe { vk.vk_allocate_descriptor_sets(device, &info, &mut sets) }, "vkAllocateDescriptorSets");
        check(unsafe { vk.vk_free_descriptor_sets(device, pool, &sets) }, "vkFreeDescriptorSets");
    }

    unsafe {
        vk.vk_destroy_descriptor_pool(device, pool);
        vk.vk_destroy_descriptor_set_layout(device, layout);
    }
}

#[test]
fn names_the_errors() {
    assert_eq!(VkResult::VK_ERROR_DEVICE_LOST.to_string(), "VK_ERROR_DEVICE_LOST");
    assert_eq!(format!("{:?}", VkResult::VK_ERROR_DEVICE_LOST), "VK_ERROR_DEVICE_LOST");

    // Un pilote plus récent que le binding peut renvoyer un code inconnu : il reste au moins son numéro.
    assert_eq!(VkResult::from(-1234).to_string(), "VkResult(-1234)");

    // De même pour les constantes citées par les erreurs de toolkit.
    assert_eq!(VkImageLayout::VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL.to_string(), "VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL");
    assert_eq!(VkImageLayout(-1).to_string(), "VkImageLayout(-1)");
    assert_eq!(VkDescriptorType::VK_DESCRIPTOR_TYPE_SAMPLER.to_string(), "VK_DESCRIPTOR_TYPE_SAMPLER");
}
