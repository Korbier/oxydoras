use std::sync::Arc;
use tracing::trace;
use crate::binding::vk_extension::vk_khr_swapchain::vk_extension::{vk_acquire_next_image_khr, vk_queue_present_khr};
use crate::binding::vk_extension::vk_khr_swapchain::vk_present_info_khr::VkPresentInfoKHR;
use crate::binding::vk_vulkan::VkVulkan;
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::binding::vk_vulkan_1_0::vk_flags::VkPipelineStageFlags;
use crate::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_submit_info::VkSubmitInfo;
use crate::engine::command::managed_command_buffer::ManagedCommandBuffer;
use crate::engine::sync::managed_fence::ManagedFence;
use crate::engine::sync::managed_semaphore::ManagedSemaphore;
use crate::engine::vulkan_context::VulkanContext;
use crate::errors::vk_error::VkError;

pub struct VulkanRendererDescription {

}

pub struct VulkanRenderer {
    context: Arc<VulkanContext>,
    should_resize: bool,

    // Buffers de handles réutilisés d'une frame à l'autre pour `present()` : `Vec::clear()`
    // conserve la capacité déjà allouée, ce qui évite de réallouer 3 `Vec` à chaque appel
    // (auparavant fait via `.collect()` sur des `Vec` fraîchement créés).
    wait_semaphores_scratch: Vec<VkNonDispatchableHandle>,
    signal_semaphores_scratch: Vec<VkNonDispatchableHandle>,
    command_buffers_scratch: Vec<VkHandle>,
}

impl VulkanRenderer {

    pub fn new(context: Arc<VulkanContext>, _description: &VulkanRendererDescription) -> Result<VulkanRenderer, VkError> {
        Ok(VulkanRenderer {
            context: context.clone(),
            should_resize: false,
            wait_semaphores_scratch: Vec::new(),
            signal_semaphores_scratch: Vec::new(),
            command_buffers_scratch: Vec::new(),
        })
    }

    fn vulkan(&self) -> &VkVulkan {
        self.context.vulkan()
    }

}

impl VulkanRenderer {

    pub fn needs_swapchain_recreation(&self) -> bool {
        self.should_resize
    }

    pub fn pre_render(&mut self) -> Result<bool, VkError> {

        let should_resize = self.should_resize;

        if self.should_resize {
            trace!("Resize detected, recreating swap chain");
            self.context.recreate_swap_chain()?;
            self.should_resize = false;
        }

        Ok(should_resize)

    }

    pub fn post_render(&mut self) -> Result<(), VkError> {
        Ok(())
    }

}


impl VulkanRenderer {

    pub fn acquire(&mut self, semaphore: &ManagedSemaphore) -> u32 {

        let mut image_index: u32 = 0;
        let vk_instance = self.context.instance().handle();
        let vk_device = self.context.device().handle();

        // Le read guard doit rester vivant pendant tout l'appel Vulkan : si on se contentait de
        // recuperer `.handle()` dans une variable temporaire, le RwLockReadGuard serait relache
        // avant meme l'appel a vk_acquire_next_image_khr, ce qui laisserait une fenetre ou
        // `recreate_swap_chain()` (write lock) pourrait detruire ce swapchain entre-temps
        // (use-after-free en cas d'usage multi-thread).
        let swap_chain_guard = self.context.swap_chain();
        let vk_swap_chain = swap_chain_guard.handle();

        let result = vk_acquire_next_image_khr(
            self.vulkan(),
            vk_instance, vk_device, vk_swap_chain,
            u64::MAX, semaphore.semaphore().handle(),
            VkNonDispatchableHandle::null(),
            &mut image_index
        );

        drop(swap_chain_guard);

        if result == VkResult::VK_ERROR_OUT_OF_DATE_KHR {
            self.should_resize = true
        }

        image_index

    }

    pub fn present(
        &mut self,
        command_buffers: &[&ManagedCommandBuffer],
        fence: &ManagedFence,
        wait_semaphores: &[&ManagedSemaphore],
        signal_semaphores: &[&ManagedSemaphore],
        image_index: u32,
    ) {

        let instance = self.context.instance();
        let device = self.context.device();
        let swap_chain = self.context.swap_chain();

        // `clear()` conserve la capacité déjà allouée par les frames précédentes : après les
        // premières frames, plus aucune allocation n'est faite ici (voir T038).
        self.wait_semaphores_scratch.clear();
        self.wait_semaphores_scratch.extend(wait_semaphores.iter().map(|sem| sem.semaphore().handle()));

        self.signal_semaphores_scratch.clear();
        self.signal_semaphores_scratch.extend(signal_semaphores.iter().map(|sem| sem.semaphore().handle()));

        self.command_buffers_scratch.clear();
        self.command_buffers_scratch.extend(command_buffers.iter().map(|buf| buf.command_buffer().handle()));

        let submit_info = VkSubmitInfo {
            p_wait_dst_stage_mask: [VkPipelineStageFlags::VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT].as_ptr(),
            wait_semaphore_count: self.wait_semaphores_scratch.len() as _,
            p_wait_semaphores: self.wait_semaphores_scratch.as_ptr(),
            signal_semaphore_count: self.signal_semaphores_scratch.len() as _,
            p_signal_semaphores: self.signal_semaphores_scratch.as_ptr(),
            command_buffer_count: self.command_buffers_scratch.len() as _,
            p_command_buffers: self.command_buffers_scratch.as_ptr(),
            ..Default::default()
        };

        self.vulkan().vk_vulkan_1_0.vk_queue_submit(
            &device.vk_graphic_queue,
            &[submit_info],
            fence.fence().handle()
        );

        let mut present_info = VkPresentInfoKHR {
            wait_semaphore_count: self.signal_semaphores_scratch.len() as _,
            p_wait_semaphores: self.signal_semaphores_scratch.as_ptr(),
            swapchain_count: 1,
            p_swapchains: &swap_chain.swap_chain().handle(),
            p_image_indices: &image_index,
            ..Default::default()
        };

        let result = vk_queue_present_khr(self.vulkan(), instance.vk_handle, device.vk_graphic_queue, &mut present_info);
        self.should_resize = result == VkResult::VK_ERROR_OUT_OF_DATE_KHR || result == VkResult::VK_SUBOPTIMAL_KHR;

    }

}

impl VulkanRenderer {

    pub fn wait_idle(&self) {
        self.context.vulkan().vk_vulkan_1_0.vk_device_wait_idle(&self.context.device().handle());
    }

}