//! Des fautes commises exprès, pour vérifier que les validation layers les voient.
//!
//! Sans ces tests, des layers muettes passeraient pour un moteur sans erreur.

mod commun;

use commun::{Buffer, Contexte};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_flags::VkBufferUsageFlags;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::VkBufferCopy;

#[test]
fn signale_un_usage_oublie() {
    let contexte = Contexte::new();
    let source = Buffer::new(&contexte, 16, VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_SRC_BIT);
    // La faute : ce buffer reçoit une copie, il lui faudrait TRANSFER_DST.
    let destination = Buffer::new(&contexte, 16, VkBufferUsageFlags::VK_BUFFER_USAGE_VERTEX_BUFFER_BIT);

    contexte.executer(|commandes| {
        contexte.vulkan.v1_0().vk_cmd_copy_buffer(
            commandes,
            source.handle,
            destination.handle,
            &[VkBufferCopy::full(16)],
        );
    });

    let messages = contexte.prendre_messages();
    assert!(messages.iter().any(|message| message.contains("VUID-vkCmdCopyBuffer-dstBuffer-00120")), "{messages:?}");

    source.detruire(&contexte);
    destination.detruire(&contexte);
}

#[test]
fn signale_une_barriere_oubliee() {
    let contexte = Contexte::new();
    let vk = contexte.vulkan.v1_0();
    let source = Buffer::new(&contexte, 16, VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_SRC_BIT);
    let destination = Buffer::new(&contexte, 16, VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_DST_BIT);

    contexte.executer(|commandes| {
        let copie = [VkBufferCopy::full(16)];
        vk.vk_cmd_copy_buffer(commandes, source.handle, destination.handle, &copie);
        // La faute : sans barrière, le GPU peut exécuter ces deux écritures dans n'importe quel ordre.
        vk.vk_cmd_copy_buffer(commandes, source.handle, destination.handle, &copie);
    });

    let messages = contexte.prendre_messages();
    assert!(messages.iter().any(|message| message.contains("SYNC-HAZARD-WRITE-AFTER-WRITE")), "{messages:?}");

    source.detruire(&contexte);
    destination.detruire(&contexte);
}
