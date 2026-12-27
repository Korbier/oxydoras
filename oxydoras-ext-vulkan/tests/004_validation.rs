//! Des fautes commises exprès, pour vérifier que les validation layers les voient.
//!
//! Sans ces tests, des layers muettes passeraient pour un moteur sans erreur.

mod common;

use common::{Buffer, TestContext};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_flags::VkBufferUsageFlags;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_types::VkBufferCopy;

#[test]
fn reports_a_forgotten_usage() {
    let context = TestContext::new();
    let source = Buffer::new(&context, 16, VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_SRC_BIT);

    // La faute : ce buffer reçoit une copie, il lui faudrait TRANSFER_DST.
    let destination = Buffer::new(&context, 16, VkBufferUsageFlags::VK_BUFFER_USAGE_VERTEX_BUFFER_BIT);

    context.execute(|commands| {
        unsafe { context.vulkan.v1_0().vk_cmd_copy_buffer(commands, source.handle, destination.handle, &[VkBufferCopy::full(16)]) };
    });

    let messages = context.take_messages();
    assert!(messages.iter().any(|message| message.contains("VUID-vkCmdCopyBuffer-dstBuffer-00120")), "{messages:?}");

    source.destroy(&context);
    destination.destroy(&context);
}

#[test]
fn reports_a_forgotten_barrier() {
    let context = TestContext::new();
    let vk = context.vulkan.v1_0();
    let source = Buffer::new(&context, 16, VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_SRC_BIT);
    let destination = Buffer::new(&context, 16, VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_DST_BIT);

    context.execute(|commands| {
        let copy = [VkBufferCopy::full(16)];
        unsafe { vk.vk_cmd_copy_buffer(commands, source.handle, destination.handle, &copy) };

        // La faute : sans barrière, le GPU peut exécuter ces deux écritures dans n'importe quel ordre.
        unsafe { vk.vk_cmd_copy_buffer(commands, source.handle, destination.handle, &copy) };
    });

    let messages = context.take_messages();
    assert!(messages.iter().any(|message| message.contains("SYNC-HAZARD-WRITE-AFTER-WRITE")), "{messages:?}");

    source.destroy(&context);
    destination.destroy(&context);
}
