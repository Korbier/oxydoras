use std::sync::Arc;
use crate::binding::vk_extension::vk_khr_swapchain::vk_present_info_khr::VkPresentInfoKHR;
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::binding::vk_vulkan_1_0::vk_flags::VkPipelineStageFlags;
use crate::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_submit_info::VkSubmitInfo;
use crate::errors::vk_error::VkError;
use crate::toolkit::command::command_buffer::CommandBuffer;
use crate::toolkit::swap_chain::SwapChain;
use crate::toolkit::sync::fence::Fence;
use crate::toolkit::sync::semaphore::Semaphore;
use crate::wrappers::{RawDevice, RawQueue};

/// Un envoi à une queue. Le cas simple : `SubmitDescription { command_buffers: &[&commandes], ..Default::default() }`.
#[derive(Debug, Default, Clone, Copy)]
pub struct SubmitDescription<'a> {
    /// Démarrés dans cet ordre. Leur famille de queues est celle de la queue.
    pub command_buffers: &'a [&'a CommandBuffer],

    /// Les sémaphores à attendre, chacun avec les étapes du pipeline qu'il bloque. Pour une image du swapchain : celui de
    /// l'acquisition, avec `COLOR_ATTACHMENT_OUTPUT`.
    pub wait_semaphores: &'a [(&'a Semaphore, VkPipelineStageFlags)],

    /// Signalés quand tous les command buffers sont terminés. Pour une image du swapchain : `SwapChainImage::present_semaphore`,
    /// que la présentation attend.
    pub signal_semaphores: &'a [&'a Semaphore],
}

/// Ce qu'il faut faire du swapchain après une présentation.
#[must_use]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PresentStatus {
    /// Rien, il convient toujours à la fenêtre.
    UpToDate,

    /// Le recréer avec `SwapChain::recreate` : la fenêtre a changé, par exemple de taille.
    SwapChainOutdated,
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

    /// La famille de la queue, celle que demande `CommandPoolDescription`.
    pub fn queue_family_index(&self) -> u32 {
        self.raw_queue.queue_family_index()
    }

    /// Envoie des command buffers au GPU, sans attendre qu'il ait fini. `fence`, si elle est donnée, sera signalée à la fin.
    ///
    /// Jusque-là, c'est à l'appelant de garder en vie tout ce que cite l'envoi : command buffers, sémaphores, fence, et les
    /// objets dont les commandes se servent. La fence ne doit pas être déjà signalée : appeler `Fence::reset` avant de la réutiliser.
    pub fn submit(&self, description: &SubmitDescription, fence: Option<&Fence>) -> Result<(), VkError> {
        let command_buffers: Vec<VkHandle> = description.command_buffers.iter().map(|command_buffer| command_buffer.handle()).collect();
        let (wait_semaphores, wait_stages): (Vec<VkNonDispatchableHandle>, Vec<VkPipelineStageFlags>) = description.wait_semaphores.iter().map(|(semaphore, stages)| (semaphore.handle(), *stages)).unzip();
        let signal_semaphores: Vec<VkNonDispatchableHandle> = description.signal_semaphores.iter().map(|semaphore| semaphore.handle()).collect();

        let submit_info = VkSubmitInfo::default().wait_semaphores(&wait_semaphores, &wait_stages).command_buffers(&command_buffers).signal_semaphores(&signal_semaphores);
        let fence = fence.map(Fence::handle).unwrap_or_default();

        // SAFETY: la queue et son device sont valides tant que `self` existe, et les handles viennent d'objets vivants. `Queue`
        // n'est pas `Send` : un seul thread s'en sert. Le reste revient à l'appelant, voir au-dessus.
        unsafe { self.raw_queue.device().vulkan().v1_0().vk_queue_submit(&self.handle(), &[submit_info], fence) }.into_result()
    }

    /// Affiche une image dans la fenêtre, une fois son dessin terminé. À appeler sur `Device::present_queue`.
    ///
    /// `image_index` vient de `SwapChain::acquire`. L'image est dans la disposition `PRESENT_SRC`, et un `submit` signale son
    /// `SwapChainImage::present_semaphore` : c'est lui que la présentation attend.
    pub fn present(&self, swap_chain: &SwapChain, image_index: usize) -> Result<PresentStatus, VkError> {
        let wait_semaphores = [swap_chain.image(image_index).present_semaphore().handle()];
        let (swap_chains, image_indices) = ([swap_chain.handle()], [image_index as u32]);
        let present_info = VkPresentInfoKHR::default().wait_semaphores(&wait_semaphores).swapchains(&swap_chains, &image_indices);

        // SAFETY: la queue est valide tant que `self` existe, le swapchain et le sémaphore pendant l'appel. Le reste revient à
        // l'appelant, voir au-dessus.
        match unsafe { self.raw_queue.device().vulkan().khr_swapchain()?.vk_queue_present_khr(&self.handle(), &present_info) } {
            VkResult::VK_SUCCESS => Ok(PresentStatus::UpToDate),
            VkResult::VK_SUBOPTIMAL_KHR | VkResult::VK_ERROR_OUT_OF_DATE_KHR => Ok(PresentStatus::SwapChainOutdated),
            error => Err(error.into()),
        }
    }

    /// Attend que le GPU ait terminé tout ce que cette queue a reçu.
    pub fn wait_idle(&self) -> Result<(), VkError> {
        self.raw_queue.wait_idle()
    }
}
