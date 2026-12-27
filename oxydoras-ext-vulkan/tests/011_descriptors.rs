//! Exemple : décrire les ressources d'un shader, et remplir un descriptor set.
//!
//! Vulkan lit autant d'éléments que l'annonce `descriptor_count`. Les setters gardent donc le compteur et le
//! tableau ensemble, quel que soit l'ordre des appels.

mod common;

use common::{Buffer, TestContext, check};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_constants::VkDescriptorType;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_descriptor_buffer_info::VkDescriptorBufferInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_descriptor_pool_create_info::VkDescriptorPoolCreateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_descriptor_set_allocate_info::VkDescriptorSetAllocateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_descriptor_set_layout_binding::VkDescriptorSetLayoutBinding;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_descriptor_set_layout_create_info::VkDescriptorSetLayoutCreateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_flags::{VkBufferUsageFlags, VkShaderStageFlags};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_sampler_create_info::VkSamplerCreateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_types::VkDescriptorPoolSize;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_write_descriptor_set::VkWriteDescriptorSet;

#[test]
fn fills_a_descriptor_set() {
    let context = TestContext::new();
    let (vk, device) = (context.vulkan.v1_0(), &context.device);

    // 1. Le layout : deux uniform buffers, et un sampler choisi une fois pour toutes.
    let mut sampler = VkNonDispatchableHandle::null();
    check(unsafe { vk.vk_create_sampler(device, &VkSamplerCreateInfo::default(), &mut sampler) }, "vkCreateSampler");
    let samplers = [sampler];
    let uniform = VkDescriptorType::VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER;
    let bindings = [
        VkDescriptorSetLayoutBinding::default().binding(0).descriptor_type(uniform).descriptor_count(2).stage_flags(VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT),
        VkDescriptorSetLayoutBinding::default().binding(1).descriptor_type(VkDescriptorType::VK_DESCRIPTOR_TYPE_SAMPLER).immutable_samplers(&samplers).stage_flags(VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT),
    ];
    let mut layout = VkNonDispatchableHandle::null();
    check(unsafe { vk.vk_create_descriptor_set_layout(device, &VkDescriptorSetLayoutCreateInfo::default().bindings(&bindings), &mut layout) }, "vkCreateDescriptorSetLayout");

    // 2. Un set de ce layout, pris dans un pool.
    let pool_sizes = [VkDescriptorPoolSize { descriptor_type: uniform, descriptor_count: 2 }, VkDescriptorPoolSize { descriptor_type: VkDescriptorType::VK_DESCRIPTOR_TYPE_SAMPLER, descriptor_count: 1 }];
    let mut pool = VkNonDispatchableHandle::null();
    check(unsafe { vk.vk_create_descriptor_pool(device, &VkDescriptorPoolCreateInfo::default().max_sets(1).pool_sizes(&pool_sizes), &mut pool) }, "vkCreateDescriptorPool");
    let layouts = [layout];
    let mut sets = [VkNonDispatchableHandle::null()];
    check(unsafe { vk.vk_allocate_descriptor_sets(device, &VkDescriptorSetAllocateInfo::default().descriptor_pool(pool).set_layouts(&layouts), &mut sets) }, "vkAllocateDescriptorSets");

    // 3. Les deux buffers d'un coup. Le sampler est déjà dans le layout.
    let buffer = Buffer::new(&context, 512, VkBufferUsageFlags::VK_BUFFER_USAGE_UNIFORM_BUFFER_BIT);
    let buffers = [VkDescriptorBufferInfo { buffer: buffer.handle, offset: 0, range: 256 }, VkDescriptorBufferInfo { buffer: buffer.handle, offset: 256, range: 256 }];
    unsafe { vk.vk_update_descriptor_sets(device, &[VkWriteDescriptorSet::default().dst_set(sets[0]).dst_binding(0).descriptor_type(uniform).buffer_infos(&buffers)], &[]) };

    buffer.destroy(&context);
    unsafe { vk.vk_destroy_descriptor_pool(device, pool) }; // libère aussi ses sets
    unsafe {
        vk.vk_destroy_descriptor_set_layout(device, layout);
        vk.vk_destroy_sampler(device, sampler);
    }
}

/// Les pointeurs sont privés : on les lit dans l'affichage `Debug`.
#[track_caller]
fn assert_contains(structure: &impl std::fmt::Debug, expected: &str) {
    let text = format!("{structure:?}");
    assert!(text.contains(expected), "{expected} absent de {text}");
}

#[test]
fn a_new_count_removes_the_samplers_from_the_layout() {
    let samplers = [VkNonDispatchableHandle::null()];
    let binding = VkDescriptorSetLayoutBinding::default().immutable_samplers(&samplers).descriptor_count(100_000);

    assert_contains(&binding, "descriptor_count: 100000");
    assert_contains(&binding, "p_immutable_samplers: 0x0");
}

#[test]
fn only_the_last_data_counts() {
    let buffers = [VkDescriptorBufferInfo { buffer: VkNonDispatchableHandle::null(), offset: 0, range: 0 }];
    let views = [VkNonDispatchableHandle::null(); 3];

    let write = VkWriteDescriptorSet::default().buffer_infos(&buffers).texel_buffer_views(&views);
    assert_contains(&write, "descriptor_count: 3");
    assert_contains(&write, "p_buffer_info: 0x0");

    let write = VkWriteDescriptorSet::default().texel_buffer_views(&views).buffer_infos(&buffers);
    assert_contains(&write, "descriptor_count: 1");
    assert_contains(&write, "p_texel_buffer_view: 0x0");
}
