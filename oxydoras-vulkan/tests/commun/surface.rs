use std::ffi::{CStr, c_void};
use std::ptr;

use oxydoras_vulkan::binding::VkVoidResult;
use oxydoras_vulkan::binding::vk_vulkan::VkVulkan;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkInfoStructureType, VkResult};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;

use super::verifier;

pub const EXT_HEADLESS_SURFACE_NAME: &CStr = c"VK_EXT_headless_surface";

/// Une surface qui se comporte comme une fenêtre, mais n'affiche rien. Dans le moteur, c'est la fenêtre qui la fournit.
///
/// `VK_EXT_headless_surface` ne sert qu'aux tests : ses déclarations restent ici.
pub fn creer_surface_sans_fenetre(vulkan: &VkVulkan, instance: &VkHandle) -> VkNonDispatchableHandle {
    #[repr(C)]
    struct HeadlessSurfaceCreateInfo {
        s_type: VkInfoStructureType,
        p_next: *const c_void,
        flags: u32,
    }
    type Creer = unsafe extern "system" fn(VkHandle, *const HeadlessSurfaceCreateInfo, *const c_void, *mut VkNonDispatchableHandle) -> VkResult;

    let creer = unsafe { vulkan.v1_0().vk_get_instance_proc_addr(instance, c"vkCreateHeadlessSurfaceEXT") };

    // SAFETY: `Creer` est la signature de la fonction, et l'extension est activée.
    let creer = unsafe { std::mem::transmute::<VkVoidResult, Option<Creer>>(creer) }.expect("surface sans fenêtre");
    let info = HeadlessSurfaceCreateInfo { s_type: VkInfoStructureType(1_000_256_000), p_next: ptr::null(), flags: 0 };
    let mut surface = VkNonDispatchableHandle::null();

    // SAFETY: les pointeurs sont valides pendant l'appel.
    verifier(unsafe { creer(*instance, &info, ptr::null(), &mut surface) }, "vkCreateHeadlessSurfaceEXT");
    surface
}
