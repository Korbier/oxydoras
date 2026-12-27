//! Exemple : copier un buffer dans un autre avec le GPU, puis relire le résultat.

mod common;

use common::{Buffer, TestContext};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_buffer_memory_barrier::VkBufferMemoryBarrier;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_flags::{VkAccessFlags, VkBufferUsageFlags, VkDependencyFlags, VkPipelineStageFlags};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_types::VkBufferCopy;

#[test]
fn copies_a_buffer() {
    let context = TestContext::new();
    let vk = context.vulkan.v1_0();

    let source = Buffer::new(&context, 256, VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_SRC_BIT);
    let destination = Buffer::new(&context, 256, VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_DST_BIT);
    let expected: Vec<u8> = (0..=255).collect();
    source.write(&expected);
    destination.write(&[0u8; 256]);

    context.execute(|commands| {
        unsafe { vk.vk_cmd_copy_buffer(commands, source.handle, destination.handle, &[VkBufferCopy::full(source.size)]) };

        // La fence prévient que la copie est finie. Cette barrière rend en plus les octets visibles du CPU.
        let barrier = VkBufferMemoryBarrier::default().src_access_mask(VkAccessFlags::VK_ACCESS_TRANSFER_WRITE_BIT).dst_access_mask(VkAccessFlags::VK_ACCESS_HOST_READ_BIT).buffer(destination.handle).size(destination.size);
        unsafe { vk.vk_cmd_pipeline_barrier(commands, VkPipelineStageFlags::VK_PIPELINE_STAGE_TRANSFER_BIT, VkPipelineStageFlags::VK_PIPELINE_STAGE_HOST_BIT, VkDependencyFlags::empty(), &[], &[barrier], &[]) };
    });

    assert_eq!(destination.read(), expected);

    source.destroy(&context);
    destination.destroy(&context);
}
