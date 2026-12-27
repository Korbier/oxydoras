use std::ffi::{CStr, c_char};
use crate::binding::vk_device_fn::VkDeviceFn;
use crate::binding::vk_library::VkLibrary;
use crate::binding::vk_load_error::VkLoadError;
use crate::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use crate::binding::VkVoidResult;

type VkGetDeviceProcAddr = unsafe extern "system" fn(device: *const u8, p_name: *const c_char) -> VkVoidResult;

/// Fournit les fonctions des tables, en choisissant où les prendre.
pub(crate) struct VkLoader<'a> {
    library: &'a VkLibrary,
    device: Option<(VkGetDeviceProcAddr, VkHandle)>,
}

impl<'a> VkLoader<'a> {
    /// Prend tout dans la bibliothèque : chaque commande passe par le relais du loader Vulkan.
    pub(crate) fn new(library: &'a VkLibrary) -> Self {
        Self { library, device: None }
    }

    /// Demande les fonctions de device à `device`, ce qui évite le relais.
    pub(crate) fn for_device(library: &'a VkLibrary, device: &VkHandle) -> Result<Self, VkLoadError> {
        // SAFETY: le type est la signature de la fonction, et `VkVulkan` garde la bibliothèque chargée.
        let get_proc_addr = unsafe { library.get::<VkGetDeviceProcAddr>(c"vkGetDeviceProcAddr")? };
        Ok(Self { library, device: Some((get_proc_addr, *device)) })
    }

    /// Charge une fonction globale, d'instance ou de physical device.
    ///
    /// Sert aussi pour `vkDestroyDevice`, qu'il faut pouvoir appeler si `for_device` a échoué.
    ///
    /// # Safety
    /// Mêmes conditions que `VkLibrary::get`.
    pub(crate) unsafe fn get<T: Copy>(&self, name: &'static CStr) -> Result<T, VkLoadError> {
        // SAFETY: mêmes conditions, garanties par l'appelant.
        unsafe { self.library.get(name) }
    }

    /// Charge une fonction dont le premier paramètre est un device, une queue ou un command buffer.
    ///
    /// # Safety
    /// Mêmes conditions que `VkLibrary::get`. Si le loader vise un device, la fonction ne doit servir
    /// qu'avec lui, ses queues et ses command buffers.
    pub(crate) unsafe fn get_device<T: Copy>(&self, name: &'static CStr) -> Result<VkDeviceFn<T>, VkLoadError> {
        const { assert!(size_of::<T>() == size_of::<unsafe extern "system" fn()>(), "T doit être un pointeur de fonction") };

        let Some((get_proc_addr, device)) = self.device else {
            // SAFETY: mêmes conditions, garanties par l'appelant.
            let function = unsafe { self.library.get(name)? };
            return Ok(VkDeviceFn::relayed(function, name));
        };

        // SAFETY: `name` est une chaîne C valide, et l'appelant de `for_device` a donné un device valide.
        let function = unsafe { get_proc_addr(device.raw_ptr(), name.as_ptr()) }.ok_or(VkLoadError::Command { name })?;

        // SAFETY: les tailles sont égales, et l'appelant garantit la signature.
        Ok(VkDeviceFn::direct(unsafe { std::mem::transmute_copy(&function) }))
    }
}
