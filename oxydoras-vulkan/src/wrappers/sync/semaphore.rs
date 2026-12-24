use std::sync::Arc;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_semaphore_create_info::VkSemaphoreCreateInfo;
use crate::errors::vk_error::VkError;
use crate::wrappers::RawDevice;

#[derive(Debug)]
pub struct RawSemaphore {
    vk_handle: VkNonDispatchableHandle,
    device: Arc<RawDevice>,
}

impl RawSemaphore {
    pub fn new(device: &Arc<RawDevice>) -> Result<Self, VkError> {
        let create_info = VkSemaphoreCreateInfo::default();

        let mut vk_handle = VkNonDispatchableHandle::default();
        // SAFETY: le device est valide, et la description ne contient que des données qui vivent jusqu'à la fin de l'appel.
        unsafe { device.vulkan().v1_0().vk_create_semaphore(&device.handle(), &create_info, &mut vk_handle) }.into_result()?;

        Ok(Self { vk_handle, device: Arc::clone(device) })
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle
    }
}

impl Drop for RawSemaphore {
    fn drop(&mut self) {
        // SAFETY: le handle vient de `new`, et `Drop` ne passe qu'une fois. Le GPU ne doit plus s'en servir : voir `wrappers`.
        unsafe { self.device.vulkan().v1_0().vk_destroy_semaphore(&self.device.handle(), self.vk_handle) };
    }
}
