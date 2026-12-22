use std::ffi::c_void;
use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_flags::VkPipelineStageFlags;
use crate::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use std::marker::PhantomData;
use crate::binding::vk_chain::{VkExtends, chain_next};

#[repr(C)]
#[derive(Debug)]
pub struct VkSubmitInfo<'a> {
    pub s_type: VkInfoStructureType,
    p_next: *const c_void,
    wait_semaphore_count: u32,
    p_wait_semaphores: *const VkNonDispatchableHandle,
    p_wait_dst_stage_mask: *const VkPipelineStageFlags,
    command_buffer_count: u32,
    p_command_buffers: *const VkHandle,
    signal_semaphore_count: u32,
    p_signal_semaphores: *const VkNonDispatchableHandle,
    _marker: PhantomData<&'a ()>,
}

impl<'a> VkSubmitInfo<'a> {
    /// Sémaphores à attendre, chacun avec les étapes du pipeline qu'il bloque.
    ///
    /// # Panics
    /// Si les deux slices n'ont pas la même longueur : Vulkan lirait au-delà de la plus courte.
    pub fn wait_semaphores(mut self, semaphores: &'a [VkNonDispatchableHandle], dst_stage_masks: &'a [VkPipelineStageFlags]) -> Self {
        assert_eq!(semaphores.len(), dst_stage_masks.len(), "il faut un masque d'étapes par sémaphore");
        self.wait_semaphore_count = semaphores.len() as _;
        self.p_wait_semaphores = semaphores.as_ptr();
        self.p_wait_dst_stage_mask = dst_stage_masks.as_ptr();
        self
    }

    pub fn command_buffers(mut self, command_buffers: &'a [VkHandle]) -> Self {
        self.command_buffer_count = command_buffers.len() as _;
        self.p_command_buffers = command_buffers.as_ptr();
        self
    }

    pub fn signal_semaphores(mut self, signal_semaphores: &'a [VkNonDispatchableHandle]) -> Self {
        self.signal_semaphore_count = signal_semaphores.len() as _;
        self.p_signal_semaphores = signal_semaphores.as_ptr();
        self
    }

    /// Ajoute une extension à la chaîne `p_next`.
    pub fn push_next<T: VkExtends<Self>>(mut self, next: &'a mut T) -> Self {
        self.p_next = chain_next::<Self, T>(self.p_next, next);
        self
    }
}

impl Default for VkSubmitInfo<'_> {
    fn default() -> Self {
        VkSubmitInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_SUBMIT_INFO,
            p_next: std::ptr::null(),
            wait_semaphore_count: 0,
            p_wait_semaphores: std::ptr::null(),
            p_wait_dst_stage_mask: std::ptr::null(),
            command_buffer_count: 0,
            p_command_buffers: std::ptr::null(),
            signal_semaphore_count: 0,
            p_signal_semaphores: std::ptr::null(),
            _marker: PhantomData,
        }
    }
}
