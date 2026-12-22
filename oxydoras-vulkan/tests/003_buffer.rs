//! Exemple : copier un buffer dans un autre avec le GPU, puis relire le résultat.

mod commun;

use commun::{Buffer, Contexte};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_buffer_memory_barrier::VkBufferMemoryBarrier;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_flags::{
    VkAccessFlags, VkBufferUsageFlags, VkDependencyFlags, VkPipelineStageFlags,
};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::VkBufferCopy;

#[test]
fn copie_un_buffer() {
    let contexte = Contexte::new();
    let vk = contexte.vulkan.v1_0();

    let source = Buffer::new(&contexte, 256, VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_SRC_BIT);
    let destination = Buffer::new(&contexte, 256, VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_DST_BIT);
    let attendu: Vec<u8> = (0..=255).collect();
    source.ecrire(&attendu);
    destination.ecrire(&[0u8; 256]);

    contexte.executer(|commandes| {
        vk.vk_cmd_copy_buffer(commandes, source.handle, destination.handle, &[VkBufferCopy::full(source.taille)]);

        // La fence prévient que la copie est finie. Cette barrière rend en plus les octets visibles du CPU.
        let barriere = VkBufferMemoryBarrier {
            src_access_mask: VkAccessFlags::VK_ACCESS_TRANSFER_WRITE_BIT,
            dst_access_mask: VkAccessFlags::VK_ACCESS_HOST_READ_BIT,
            buffer: destination.handle,
            size: destination.taille,
            ..Default::default()
        };
        vk.vk_cmd_pipeline_barrier(
            commandes,
            VkPipelineStageFlags::VK_PIPELINE_STAGE_TRANSFER_BIT,
            VkPipelineStageFlags::VK_PIPELINE_STAGE_HOST_BIT,
            VkDependencyFlags::empty(),
            &[],
            &[barriere],
            &[],
        );
    });

    assert_eq!(destination.lire(), attendu);

    source.detruire(&contexte);
    destination.detruire(&contexte);
}
