use std::sync::{Arc};
use oxydoras_core::common::error::CoreError;
use oxydoras_core::engine::services::renderer_service::renderer_resource::RendererResource;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::VkCommandBufferLevel;
use oxydoras_vulkan::engine::command::managed_command_buffer::ManagedCommandBuffer;
use oxydoras_vulkan::engine::command::managed_command_pool::{ManagedCommandPool, ManagedCommandPoolDescription};
use oxydoras_core::engine::services::renderer_service::frame_in_flight_manager::FrameInFlightManager;
use oxydoras_vulkan::engine::sync::managed_fence::ManagedFence;
use oxydoras_vulkan::engine::sync::managed_semaphore::{ManagedSemaphore, ManagedSemaphoreDescription};
use oxydoras_vulkan::engine::vulkan_context::VulkanContext;
use oxydoras_vulkan::engine::vulkan_renderer::VulkanRenderer;

#[derive(Debug)]
struct RendererHelperFrame {
    command_buffer: ManagedCommandBuffer,
    fence: ManagedFence,
    semaphore_acquired: ManagedSemaphore
}

pub struct RendererHelper {
    command_pool: RendererResource<ManagedCommandPool>,
    frames: RendererResource<FrameInFlightManager<RendererHelperFrame>>,
    semaphores_rendered: Vec<ManagedSemaphore>,
}

impl RendererHelper {

    pub fn new() -> Self {
        RendererHelper {
            command_pool:  RendererResource::new(),
            frames: RendererResource::new(),
            semaphores_rendered: Vec::new(),
        }
    }

    pub fn setup(&mut self, vulkan_context: Arc<VulkanContext>) -> Result<(), CoreError> {

        let command_pool = ManagedCommandPool::new(vulkan_context.clone(), ManagedCommandPoolDescription::new(vulkan_context.physical_device_selection().queue_indices.graphics_family)).map_err(|err| CoreError::VulkanError(err))?;
        self.command_pool.init(command_pool);

        let mut command_buffers = self.command_pool.get().allocate_command_buffers(VkCommandBufferLevel::VK_COMMAND_BUFFER_LEVEL_PRIMARY, vulkan_context.swap_chain().swap_chain_image_count(), ).map_err(|err| CoreError::VulkanError(err))?;

        let frames = FrameInFlightManager::create(
            vulkan_context.frames_in_flight() as _,
            |_| {
                Ok(
                    RendererHelperFrame {
                        command_buffer: command_buffers.remove(0),
                        fence: ManagedFence::signaled(vulkan_context.clone()).map_err(|err| CoreError::VulkanError(err))?,
                        semaphore_acquired: ManagedSemaphore::new(vulkan_context.clone(), &ManagedSemaphoreDescription {}).map_err(|err| CoreError::VulkanError(err))?
                    }
                )
            }
        )?;
        self.frames.init(frames);

        for _ in 0..vulkan_context.swap_chain().swap_chain_image_count() {
            self.semaphores_rendered.push(ManagedSemaphore::new(vulkan_context.clone(), &ManagedSemaphoreDescription {}).map_err(|err| CoreError::VulkanError(err))?);
        }

        Ok(())

    }

    pub fn destroy(&mut self, _vulkan_context: Arc<VulkanContext>) -> Result<(), CoreError> {
        if let Some(frames) = self.frames.take() {
            for frame in &frames {
                frame.fence.destroy();
                frame.semaphore_acquired.destroy()
            }
        }

        if let Some(pool) = self.command_pool.take() {
            pool.destroy();
        }

        for semaphore in &self.semaphores_rendered {
            semaphore.destroy();
        }

        Ok(())
    }

    pub fn command_buffer(&self) -> &ManagedCommandBuffer {
        &self.frames.get().current().command_buffer
    }

    /// Index de frame-in-flight courant (0..frames_count), avant tout appel à
    /// `present_and_next` (qui avance vers la frame suivante).
    pub fn current_frame(&self) -> usize {
        self.frames.get().current_frame()
    }

    pub fn wait_and_acquire<'a>(&mut self, vk_renderer: &mut VulkanRenderer) -> u32 {

        let frame = self.frames.get_mut().current_mut();

        frame.fence.wait_for(true, u64::MAX);
        frame.fence.reset();

        vk_renderer.acquire(&frame.semaphore_acquired)

    }

    pub fn present_and_next(&mut self, vk_renderer: &mut VulkanRenderer, image_index: u32) -> Result<(), CoreError> {

        let frames = self.frames.get_mut();
        let frame = frames.current_mut();

        vk_renderer.present(&[&frame.command_buffer], &frame.fence, &[&frame.semaphore_acquired], &[&self.semaphores_rendered[image_index as usize]], image_index);
        frames.next_frame();

        Ok(())

    }

}