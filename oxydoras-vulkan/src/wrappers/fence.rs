use std::sync::Arc;
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::binding::vk_vulkan_1_0::vk_fence_create_info::VkFenceCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_flags::VkFenceCreateFlags;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_types::VkBool32;
use crate::errors::vk_error::VkError;
use crate::wrappers::device::RawDevice;

#[derive(Debug, Default, Clone, Copy)]
pub struct RawFenceDescription {
    /// Créée déjà signalée : la première attente se termine tout de suite. Utile pour la première frame.
    pub signaled: bool,
}

#[derive(Debug)]
pub struct RawFence {
    pub(crate) vk_handle: VkNonDispatchableHandle,
    device: Arc<RawDevice>,
}

/// Wrapper pattern
///
/// new(...)
///     Creates the Vulkan object.
///
/// handle()
///     Returns the underlying Vulkan handle.
impl RawFence {
    pub fn new(device: &Arc<RawDevice>, description: &RawFenceDescription) -> Result<Self, VkError> {
        let create_info = VkFenceCreateInfo::default().flags(if description.signaled {
            VkFenceCreateFlags::VK_FENCE_CREATE_SIGNALED_BIT
        } else {
            VkFenceCreateFlags::empty()
        });

        let mut vk_handle = VkNonDispatchableHandle::default();
        // SAFETY: le device est valide, et la description ne contient que des données qui vivent jusqu'à la fin de l'appel.
        let result = unsafe { device.vulkan().v1_0().vk_create_fence(&device.vk_handle, &create_info, &mut vk_handle) };
        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        Ok(Self { vk_handle, device: Arc::clone(device) })
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle
    }
}

impl Drop for RawFence {
    fn drop(&mut self) {
        // SAFETY: le handle vient de `new`, et `Drop` ne passe qu'une fois. Le GPU ne doit plus s'en servir : voir `wrappers`.
        unsafe { self.device.vulkan().v1_0().vk_destroy_fence(&self.device.vk_handle, self.vk_handle) };
    }
}

impl RawFence {
    /// `true` si la fence est signalée, `false` si `timeout`, en nanosecondes, est écoulé avant.
    ///
    /// Un `timeout` de 0 n'attend pas : il indique seulement si le GPU a fini.
    pub fn wait_for(&self, wait_all: bool, timeout: u64) -> Result<bool, VkError> {
        // SAFETY: la fence et son device sont valides tant que `self` existe.
        match unsafe { self.device.vulkan().v1_0().vk_wait_for_fences(&self.device.vk_handle, &[self.vk_handle], VkBool32::from_bool(wait_all), timeout) } {
            VkResult::VK_SUCCESS => Ok(true),
            VkResult::VK_TIMEOUT => Ok(false),
            erreur => Err(erreur.into()),
        }
    }

    pub fn reset(&self) -> Result<(), VkError> {
        // SAFETY: la fence et son device sont valides tant que `self` existe. Le GPU ne doit plus devoir la signaler.
        unsafe { self.device.vulkan().v1_0().vk_reset_fences(&self.device.vk_handle, &[self.vk_handle]) }.into_result()
    }
}
