//! Exemple : décrire les ressources d'un shader, et remplir un descriptor set.
//!
//! Vulkan lit autant d'éléments que l'annonce `descriptor_count`. Les setters gardent donc le compteur et le
//! tableau ensemble, quel que soit l'ordre des appels.

mod commun;

use commun::{Buffer, Contexte, verifier};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::VkDescriptorType;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_descriptor_buffer_info::VkDescriptorBufferInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_descriptor_pool_create_info::VkDescriptorPoolCreateInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_descriptor_set_allocate_info::VkDescriptorSetAllocateInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_descriptor_set_layout_binding::VkDescriptorSetLayoutBinding;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_descriptor_set_layout_create_info::VkDescriptorSetLayoutCreateInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_flags::{VkBufferUsageFlags, VkShaderStageFlags};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_sampler_create_info::VkSamplerCreateInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::VkDescriptorPoolSize;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_write_descriptor_set::VkWriteDescriptorSet;

#[test]
fn remplit_un_descriptor_set() {
    let contexte = Contexte::new();
    let (vk, device) = (contexte.vulkan.v1_0(), &contexte.device);

    // 1. Le layout : deux uniform buffers, et un sampler choisi une fois pour toutes.
    let mut sampler = VkNonDispatchableHandle::null();
    verifier(unsafe { vk.vk_create_sampler(device, &VkSamplerCreateInfo::default(), &mut sampler) }, "vkCreateSampler");
    let samplers = [sampler];
    let uniform = VkDescriptorType::VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER;
    let bindings = [
        VkDescriptorSetLayoutBinding::default().binding(0).descriptor_type(uniform).descriptor_count(2).stage_flags(VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT),
        VkDescriptorSetLayoutBinding::default().binding(1).descriptor_type(VkDescriptorType::VK_DESCRIPTOR_TYPE_SAMPLER).immutable_samplers(&samplers).stage_flags(VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT),
    ];
    let mut layout = VkNonDispatchableHandle::null();
    verifier(unsafe { vk.vk_create_descriptor_set_layout(device, &VkDescriptorSetLayoutCreateInfo::default().bindings(&bindings), &mut layout) }, "vkCreateDescriptorSetLayout");

    // 2. Un set de ce layout, pris dans un pool.
    let tailles = [VkDescriptorPoolSize { descriptor_type: uniform, descriptor_count: 2 }, VkDescriptorPoolSize { descriptor_type: VkDescriptorType::VK_DESCRIPTOR_TYPE_SAMPLER, descriptor_count: 1 }];
    let mut pool = VkNonDispatchableHandle::null();
    verifier(unsafe { vk.vk_create_descriptor_pool(device, &VkDescriptorPoolCreateInfo::default().max_sets(1).pool_sizes(&tailles), &mut pool) }, "vkCreateDescriptorPool");
    let layouts = [layout];
    let mut sets = [VkNonDispatchableHandle::null()];
    verifier(unsafe { vk.vk_allocate_descriptor_sets(device, &VkDescriptorSetAllocateInfo::default().descriptor_pool(pool).set_layouts(&layouts), &mut sets) }, "vkAllocateDescriptorSets");

    // 3. Les deux buffers d'un coup. Le sampler est déjà dans le layout.
    let buffer = Buffer::new(&contexte, 512, VkBufferUsageFlags::VK_BUFFER_USAGE_UNIFORM_BUFFER_BIT);
    let buffers = [VkDescriptorBufferInfo { buffer: buffer.handle, offset: 0, range: 256 }, VkDescriptorBufferInfo { buffer: buffer.handle, offset: 256, range: 256 }];
    unsafe { vk.vk_update_descriptor_sets(device, &[VkWriteDescriptorSet::default().dst_set(sets[0]).dst_binding(0).descriptor_type(uniform).buffer_infos(&buffers)], &[]) };

    buffer.detruire(&contexte);
    unsafe { vk.vk_destroy_descriptor_pool(device, pool) }; // libère aussi ses sets
    unsafe {
        vk.vk_destroy_descriptor_set_layout(device, layout);
        vk.vk_destroy_sampler(device, sampler);
    }
}

/// Les pointeurs sont privés : on les lit dans l'affichage `Debug`.
#[track_caller]
fn contient(structure: &impl std::fmt::Debug, attendu: &str) {
    let texte = format!("{structure:?}");
    assert!(texte.contains(attendu), "{attendu} absent de {texte}");
}

#[test]
fn un_nouveau_nombre_retire_les_samplers_du_layout() {
    let samplers = [VkNonDispatchableHandle::null()];
    let binding = VkDescriptorSetLayoutBinding::default().immutable_samplers(&samplers).descriptor_count(100_000);

    contient(&binding, "descriptor_count: 100000");
    contient(&binding, "p_immutable_samplers: 0x0");
}

#[test]
fn seules_les_dernieres_donnees_comptent() {
    let buffers = [VkDescriptorBufferInfo { buffer: VkNonDispatchableHandle::null(), offset: 0, range: 0 }];
    let vues = [VkNonDispatchableHandle::null(); 3];

    let ecriture = VkWriteDescriptorSet::default().buffer_infos(&buffers).texel_buffer_views(&vues);
    contient(&ecriture, "descriptor_count: 3");
    contient(&ecriture, "p_buffer_info: 0x0");

    let ecriture = VkWriteDescriptorSet::default().texel_buffer_views(&vues).buffer_infos(&buffers);
    contient(&ecriture, "descriptor_count: 1");
    contient(&ecriture, "p_texel_buffer_view: 0x0");
}
