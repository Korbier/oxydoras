//! Exemple : allouer plusieurs objets en un appel. Vulkan écrit autant de handles qu'on en demande.
//!
//! Vulkan ne connaît pas la taille des slices. C'est donc le binding qui la vérifie : une slice trop courte arrête
//! le programme avec un message, au lieu d'écraser la mémoire voisine.

mod common;

use common::{TestContext, check};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_command_buffer_allocate_info::VkCommandBufferAllocateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_descriptor_pool_create_info::VkDescriptorPoolCreateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_descriptor_set_allocate_info::VkDescriptorSetAllocateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_descriptor_set_layout_create_info::VkDescriptorSetLayoutCreateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;

const NULL: VkNonDispatchableHandle = VkNonDispatchableHandle(std::ptr::null_mut());

#[test]
fn allocates_two_descriptor_sets() {
    let context = TestContext::new();
    let (vk, device) = (context.vulkan.v1_0(), &context.device);

    let mut layout = NULL;
    check(unsafe { vk.vk_create_descriptor_set_layout(device, &VkDescriptorSetLayoutCreateInfo::default(), &mut layout) }, "vkCreateDescriptorSetLayout");
    let mut pool = NULL;
    check(unsafe { vk.vk_create_descriptor_pool(device, &VkDescriptorPoolCreateInfo::default().max_sets(2), &mut pool) }, "vkCreateDescriptorPool");

    // Un layout par set demandé, même si c'est deux fois le même, et une place par set.
    let layouts = [layout, layout];
    let info = VkDescriptorSetAllocateInfo::default().descriptor_pool(pool).set_layouts(&layouts);
    let mut sets = [NULL; 2];
    check(unsafe { vk.vk_allocate_descriptor_sets(device, &info, &mut sets) }, "vkAllocateDescriptorSets");
    assert!(!sets[0].is_null() && !sets[1].is_null());
    assert_ne!(sets[0], sets[1]);

    unsafe { vk.vk_destroy_descriptor_pool(device, pool) }; // libère aussi ses sets
    unsafe { vk.vk_destroy_descriptor_set_layout(device, layout) };
}

#[test]
#[should_panic(expected = "une place par descriptor set")]
fn rejects_a_descriptor_set_slice_that_is_too_short() {
    let context = TestContext::new();
    let layouts = [NULL; 2];
    let info = VkDescriptorSetAllocateInfo::default().set_layouts(&layouts);
    let _ = unsafe { context.vulkan.v1_0().vk_allocate_descriptor_sets(&context.device, &info, &mut [NULL]) };
}

#[test]
#[should_panic(expected = "une place par command buffer")]
fn rejects_a_command_buffer_slice_that_is_too_short() {
    let context = TestContext::new();
    let info = VkCommandBufferAllocateInfo::default().command_buffer_count(2);
    let _ = unsafe { context.vulkan.v1_0().vk_allocate_command_buffers(&context.device, &info, &mut [VkHandle::null()]) };
}

#[test]
#[should_panic(expected = "une place par pipeline")]
fn rejects_a_pipeline_slice_of_the_wrong_size() {
    let context = TestContext::new();
    let _ = unsafe { context.vulkan.v1_0().vk_create_graphics_pipelines(&context.device, NULL, &[], &mut [NULL]) };
}

#[test]
#[should_panic(expected = "un offset par vertex buffer")]
fn rejects_a_vertex_buffer_without_offset() {
    let context = TestContext::new();
    context.execute(|commands| unsafe { context.vulkan.v1_0().vk_cmd_bind_vertex_buffers(commands, 0, &[NULL], &[]) });
}
