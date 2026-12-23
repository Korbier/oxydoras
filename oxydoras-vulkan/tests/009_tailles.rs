//! Exemple : allouer plusieurs objets en un appel. Vulkan écrit autant de handles qu'on en demande.
//!
//! Vulkan ne connaît pas la taille des slices. C'est donc le binding qui la vérifie : une slice trop courte arrête
//! le programme avec un message, au lieu d'écraser la mémoire voisine.

mod commun;

use commun::{Contexte, verifier};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_command_buffer_allocate_info::VkCommandBufferAllocateInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_descriptor_pool_create_info::VkDescriptorPoolCreateInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_descriptor_set_allocate_info::VkDescriptorSetAllocateInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_descriptor_set_layout_create_info::VkDescriptorSetLayoutCreateInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;

const NUL: VkNonDispatchableHandle = VkNonDispatchableHandle(std::ptr::null_mut());

#[test]
fn alloue_deux_descriptor_sets() {
    let contexte = Contexte::new();
    let (vk, device) = (contexte.vulkan.v1_0(), &contexte.device);

    let mut layout = NUL;
    verifier(unsafe { vk.vk_create_descriptor_set_layout(device, &VkDescriptorSetLayoutCreateInfo::default(), &mut layout) }, "vkCreateDescriptorSetLayout");
    let mut pool = NUL;
    verifier(unsafe { vk.vk_create_descriptor_pool(device, &VkDescriptorPoolCreateInfo::default().max_sets(2), &mut pool) }, "vkCreateDescriptorPool");

    // Un layout par set demandé, même si c'est deux fois le même, et une place par set.
    let layouts = [layout, layout];
    let info = VkDescriptorSetAllocateInfo::default().descriptor_pool(pool).set_layouts(&layouts);
    let mut sets = [NUL; 2];
    verifier(unsafe { vk.vk_allocate_descriptor_sets(device, &info, &mut sets) }, "vkAllocateDescriptorSets");
    assert!(!sets[0].is_null() && !sets[1].is_null());
    assert_ne!(sets[0], sets[1]);

    unsafe { vk.vk_destroy_descriptor_pool(device, pool) }; // libère aussi ses sets
    unsafe { vk.vk_destroy_descriptor_set_layout(device, layout) };
}

#[test]
#[should_panic(expected = "une place par descriptor set")]
fn refuse_une_slice_de_descriptor_sets_trop_courte() {
    let contexte = Contexte::new();
    let layouts = [NUL; 2];
    let info = VkDescriptorSetAllocateInfo::default().set_layouts(&layouts);
    let _ = unsafe { contexte.vulkan.v1_0().vk_allocate_descriptor_sets(&contexte.device, &info, &mut [NUL]) };
}

#[test]
#[should_panic(expected = "une place par command buffer")]
fn refuse_une_slice_de_command_buffers_trop_courte() {
    let contexte = Contexte::new();
    let info = VkCommandBufferAllocateInfo::default().command_buffer_count(2);
    let _ = unsafe { contexte.vulkan.v1_0().vk_allocate_command_buffers(&contexte.device, &info, &mut [VkHandle::null()]) };
}

#[test]
#[should_panic(expected = "une place par pipeline")]
fn refuse_une_slice_de_pipelines_de_la_mauvaise_taille() {
    let contexte = Contexte::new();
    let _ = unsafe { contexte.vulkan.v1_0().vk_create_graphics_pipelines(&contexte.device, NUL, &[], &mut [NUL]) };
}

#[test]
#[should_panic(expected = "un offset par vertex buffer")]
fn refuse_un_vertex_buffer_sans_offset() {
    let contexte = Contexte::new();
    contexte.executer(|commandes| unsafe { contexte.vulkan.v1_0().vk_cmd_bind_vertex_buffers(commandes, 0, &[NUL], &[]) });
}
