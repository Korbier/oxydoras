//! Exemple : envoyer des command buffers au GPU avec la `Queue` de toolkit, puis savoir quand il a fini.
//!
//! `023_dispositions.rs` montre l'envoi d'une frame, entre l'acquisition d'une image du swapchain et sa présentation.

mod commun;

use commun::ContexteToolkit;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::VkCommandBufferLevel;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_flags::{VkAccessFlags, VkBufferUsageFlags, VkPipelineStageFlags};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::VkBufferCopy;
use oxydoras_vulkan::errors::vk_error::VkError;
use oxydoras_vulkan::toolkit::buffer::Buffer;
use oxydoras_vulkan::toolkit::command::command_buffer::CommandBuffer;
use oxydoras_vulkan::toolkit::command::command_pool::{CommandPool, CommandPoolDescription};
use oxydoras_vulkan::toolkit::context::queue::SubmitDescription;
use oxydoras_vulkan::wrappers::{MemoryAccess, RawBufferDescription, RawFence, RawFenceDescription, RawSemaphore};

const COPIE: VkPipelineStageFlags = VkPipelineStageFlags::VK_PIPELINE_STAGE_TRANSFER_BIT;
const DONNEES: [u8; 4] = [1, 2, 3, 4];

/// Trois buffers, et deux command buffers : le premier copie `depart` vers `milieu`, le second `milieu` vers `arrivee`.
struct Relais {
    _depart: Buffer,
    _milieu: Buffer,
    arrivee: Buffer,
    commandes: Vec<CommandBuffer>,
}

impl Relais {
    fn new(contexte: &ContexteToolkit) -> Result<Self, VkError> {
        let creer = |usage, acces| Buffer::new(&contexte.device, &RawBufferDescription::new(DONNEES.len() as u64, usage), acces);
        let mut depart = creer(VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_SRC_BIT, MemoryAccess::CpuWrite)?;
        depart.map()?;
        depart.write(&DONNEES)?;
        let milieu = creer(VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_DST_BIT | VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_SRC_BIT, MemoryAccess::Gpu)?;
        let mut arrivee = creer(VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_DST_BIT, MemoryAccess::CpuRead)?;
        arrivee.map()?;

        let command_pool = CommandPool::new(&contexte.device, &CommandPoolDescription::new(contexte.famille))?;
        let commandes = command_pool.allocate_command_buffers(VkCommandBufferLevel::VK_COMMAND_BUFFER_LEVEL_PRIMARY, 2)?;
        let tout = VkBufferCopy::full(DONNEES.len() as u64);

        commandes[0].begin()?;
        commandes[0].transfer_buffer_to_buffer(&depart, &milieu, &tout)?;
        commandes[0].buffer_barrier(&milieu, (COPIE, VkAccessFlags::VK_ACCESS_TRANSFER_WRITE_BIT), (COPIE, VkAccessFlags::VK_ACCESS_TRANSFER_READ_BIT));
        commandes[0].end()?;

        commandes[1].begin()?;
        commandes[1].transfer_buffer_to_buffer(&milieu, &arrivee, &tout)?;
        commandes[1].buffer_barrier(&arrivee, (COPIE, VkAccessFlags::VK_ACCESS_TRANSFER_WRITE_BIT), (VkPipelineStageFlags::VK_PIPELINE_STAGE_HOST_BIT, VkAccessFlags::VK_ACCESS_HOST_READ_BIT));
        commandes[1].end()?;

        Ok(Self { _depart: depart, _milieu: milieu, arrivee, commandes })
    }
}

#[test]
fn envoie_plusieurs_command_buffers_a_la_fois() -> Result<(), VkError> {
    let contexte = ContexteToolkit::new()?;
    let relais = Relais::new(&contexte)?;
    let terminee = RawFence::new(contexte.device.raw(), &RawFenceDescription::default())?;

    // La barrière à la fin du premier vaut aussi pour le second.
    let envoi = SubmitDescription { command_buffers: &[&relais.commandes[0], &relais.commandes[1]], ..Default::default() };
    contexte.device.graphic_queue().submit(&envoi, Some(&terminee))?;

    // L'envoi n'attend pas : la fence dit quand le GPU a fini.
    assert!(terminee.wait_for(u64::MAX)?);
    assert_eq!(relais.arrivee.read()?, DONNEES);
    Ok(())
}

#[test]
fn enchaine_deux_envois_avec_un_semaphore() -> Result<(), VkError> {
    let contexte = ContexteToolkit::new()?;
    let relais = Relais::new(&contexte)?;
    let premier_fini = RawSemaphore::new(contexte.device.raw())?;
    let queue = contexte.device.graphic_queue();

    queue.submit(&SubmitDescription { command_buffers: &[&relais.commandes[0]], signal_semaphores: &[&premier_fini], ..Default::default() }, None)?;
    queue.submit(&SubmitDescription { command_buffers: &[&relais.commandes[1]], wait_semaphores: &[(&premier_fini, COPIE)], ..Default::default() }, None)?;

    // Sans fence, on peut attendre que la queue ait tout terminé.
    queue.wait_idle()?;
    assert_eq!(relais.arrivee.read()?, DONNEES);
    Ok(())
}
