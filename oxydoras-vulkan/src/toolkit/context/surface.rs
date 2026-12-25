use std::ffi::c_void;
use std::sync::Arc;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::errors::vk_error::VkError;
use crate::toolkit::context::instance::Instance;
use crate::wrappers::RawSurface;

/// Relie Vulkan à une fenêtre. À créer dans la fonction donnée à [`Context::new`](crate::toolkit::context::Context::new).
#[derive(Debug)]
pub struct Surface {
    raw_surface: Arc<RawSurface>,
}

impl Surface {
    /// La surface d'une fenêtre Windows. L'instance a besoin de l'extension `VK_KHR_win32_surface`.
    ///
    /// `hinstance` est celui du programme (`GetModuleHandleW(null)`), `hwnd` la fenêtre.
    ///
    /// # Safety
    ///
    /// `hinstance` et `hwnd` sont valides, et la fenêtre reste ouverte tant que la surface existe. Le `Context` et les swapchains
    /// la gardent en vie.
    pub unsafe fn from_win32(instance: &Instance, hinstance: *mut c_void, hwnd: *mut c_void) -> Result<Self, VkError> {
        let raw_instance = instance.raw_instance();

        let mut surface_handle = VkNonDispatchableHandle::null();
        // SAFETY: l'instance est valide, et l'appelant garantit que la fenêtre l'est aussi.
        unsafe { raw_instance.vulkan().khr_win32_surface()?.vk_create_win32_surface_khr(&raw_instance.handle(), hinstance, hwnd, &mut surface_handle) }.into_result()?;

        // SAFETY: la surface vient d'être créée avec cette instance, et rien d'autre ne la détruit.
        unsafe { Self::from_handle(instance, surface_handle) }
    }

    /// Prend possession d'une surface créée autrement, par exemple par une bibliothèque de fenêtres : `Drop` la détruira.
    ///
    /// # Safety
    ///
    /// `surface_handle` est une surface valide, créée avec `instance`, et personne d'autre ne la détruit. Sa fenêtre reste ouverte
    /// tant que la surface existe.
    pub unsafe fn from_handle(instance: &Instance, surface_handle: VkNonDispatchableHandle) -> Result<Self, VkError> {
        // SAFETY: garanti par l'appelant.
        let raw_surface = unsafe { RawSurface::from_handle(instance.raw_instance(), surface_handle) }?;
        Ok(Self { raw_surface: Arc::new(raw_surface) })
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.raw_surface.handle()
    }

    pub fn raw_surface(&self) -> &Arc<RawSurface> {
        &self.raw_surface
    }
}
