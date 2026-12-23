use std::sync::Arc;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::errors::vk_error::VkError;
use crate::wrappers::instance::RawInstance;

#[derive(Debug)]
pub struct RawSurface {
    pub(crate) vk_handle: VkNonDispatchableHandle,
    instance: Arc<RawInstance>,
}

/// Allocated by a window context.
impl RawSurface {
    /// Prend possession de la surface : `Drop` la détruira.
    ///
    /// # Safety
    ///
    /// `surface_handle` est une surface valide, créée avec `instance`, et personne d'autre ne la détruit.
    pub unsafe fn from_handle(instance: &Arc<RawInstance>, surface_handle: VkNonDispatchableHandle) -> Result<Self, VkError> {
        // Sans cette extension, `Drop` ne pourrait pas détruire la surface.
        instance.vulkan().khr_surface()?;

        Ok(Self { vk_handle: surface_handle, instance: Arc::clone(instance) })
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle
    }

    pub(crate) fn instance(&self) -> &Arc<RawInstance> {
        &self.instance
    }
}

impl Drop for RawSurface {
    fn drop(&mut self) {
        // Toujours `Ok` ici : `from_handle` l'a vérifié.
        if let Ok(khr_surface) = self.instance.vulkan().khr_surface() {
            // SAFETY: la surface nous appartient, voir `from_handle`. Ses swapchains, qui gardent un `Arc` vers elle, sont déjà détruits.
            unsafe { khr_surface.vk_destroy_surface_khr(&self.instance.vk_handle, self.vk_handle) };
        }
    }
}
