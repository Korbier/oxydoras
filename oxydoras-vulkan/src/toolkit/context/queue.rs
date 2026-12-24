use std::sync::Arc;
use crate::binding::vk_vulkan_1_0::vk_flags::VkPipelineStageFlags;
use crate::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_submit_info::VkSubmitInfo;
use crate::errors::vk_error::VkError;
use crate::toolkit::command::command_buffer::CommandBuffer;
use crate::wrappers::{RawDevice, RawFence, RawQueue, RawSemaphore};

/// Un envoi à une queue. Le cas simple : `SubmitDescription { command_buffers: &[&commandes], ..Default::default() }`.
#[derive(Debug, Default, Clone, Copy)]
pub struct SubmitDescription<'a> {
    /// Démarrés dans cet ordre. Leur famille de queues est celle de la queue.
    pub command_buffers: &'a [&'a CommandBuffer],

    /// Les sémaphores à attendre, chacun avec les étapes du pipeline qu'il bloque. Pour une image du swapchain : celui de
    /// l'acquisition, avec `COLOR_ATTACHMENT_OUTPUT`.
    pub wait_semaphores: &'a [(&'a RawSemaphore, VkPipelineStageFlags)],

    /// Signalés quand tous les command buffers sont terminés. La présentation attend l'un d'eux.
    pub signal_semaphores: &'a [&'a RawSemaphore],
}

/// Une queue du device : c'est à elle qu'on envoie les command buffers. Fournie par `Device`.
#[derive(Debug)]
pub struct Queue {
    raw_queue: RawQueue,
}

impl Queue {
    pub(crate) fn new(device: &Arc<RawDevice>, queue_family_index: u32) -> Result<Self, VkError> {
        Ok(Self { raw_queue: RawQueue::new(device, queue_family_index)? })
    }

    pub fn handle(&self) -> VkHandle {
        self.raw_queue.handle()
    }

    pub fn raw_queue(&self) -> &RawQueue {
        &self.raw_queue
    }

    /// Envoie des command buffers au GPU, sans attendre qu'il ait fini. `fence`, si elle est donnée, sera signalée à la fin.
    ///
    /// Jusque-là, c'est à l'appelant de garder en vie tout ce que cite l'envoi : command buffers, sémaphores, fence, et les
    /// objets dont les commandes se servent. La fence ne doit pas être déjà signalée : appeler `RawFence::reset` avant de la réutiliser.
    pub fn submit(&self, description: &SubmitDescription, fence: Option<&RawFence>) -> Result<(), VkError> {
        let command_buffers: Vec<VkHandle> = description.command_buffers.iter().map(|command_buffer| command_buffer.handle()).collect();
        let (wait_semaphores, wait_stages): (Vec<VkNonDispatchableHandle>, Vec<VkPipelineStageFlags>) = description.wait_semaphores.iter().map(|(semaphore, stages)| (semaphore.handle(), *stages)).unzip();
        let signal_semaphores: Vec<VkNonDispatchableHandle> = description.signal_semaphores.iter().map(|semaphore| semaphore.handle()).collect();

        let submit_info = VkSubmitInfo::default().wait_semaphores(&wait_semaphores, &wait_stages).command_buffers(&command_buffers).signal_semaphores(&signal_semaphores);
        let fence = fence.map(RawFence::handle).unwrap_or_default();

        // SAFETY: la queue et son device sont valides tant que `self` existe, et les handles viennent d'objets vivants. `Queue`
        // n'est pas `Send` : un seul thread s'en sert. Le reste revient à l'appelant, voir au-dessus.
        unsafe { self.raw_queue.device().vulkan().v1_0().vk_queue_submit(&self.handle(), &[submit_info], fence) }.into_result()
    }

    /// Attend que le GPU ait terminé tout ce que cette queue a reçu.
    pub fn wait_idle(&self) -> Result<(), VkError> {
        self.raw_queue.wait_idle()
    }
}
