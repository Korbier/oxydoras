use std::ffi::{CStr, c_void};
use std::ptr;

use oxydoras_ext_vulkan::binding::VkVoidResult;
use oxydoras_ext_vulkan::binding::vk_vulkan::VkVulkan;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkInfoStructureType, VkResult};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;

use super::check;

pub const EXT_HEADLESS_SURFACE_NAME: &CStr = c"VK_EXT_headless_surface";

/// Une surface qui se comporte comme une fenêtre, mais n'affiche rien. Dans le moteur, c'est la fenêtre qui la fournit.
///
/// `VK_EXT_headless_surface` ne sert qu'aux tests : ses déclarations restent ici.
pub fn create_headless_surface(vulkan: &VkVulkan, instance: &VkHandle) -> VkNonDispatchableHandle {
    #[repr(C)]
    struct HeadlessSurfaceCreateInfo {
        s_type: VkInfoStructureType,
        p_next: *const c_void,
        flags: u32,
    }
    type CreateHeadlessSurface = unsafe extern "system" fn(VkHandle, *const HeadlessSurfaceCreateInfo, *const c_void, *mut VkNonDispatchableHandle) -> VkResult;

    let create = unsafe { vulkan.v1_0().vk_get_instance_proc_addr(instance, c"vkCreateHeadlessSurfaceEXT") };

    // SAFETY: `CreateHeadlessSurface` est la signature de la fonction, et l'extension est activée.
    let create = unsafe { std::mem::transmute::<VkVoidResult, Option<CreateHeadlessSurface>>(create) }.expect("surface sans fenêtre");
    let info = HeadlessSurfaceCreateInfo { s_type: VkInfoStructureType(1_000_256_000), p_next: ptr::null(), flags: 0 };
    let mut surface = VkNonDispatchableHandle::null();

    // SAFETY: les pointeurs sont valides pendant l'appel.
    check(unsafe { create(*instance, &info, ptr::null(), &mut surface) }, "vkCreateHeadlessSurfaceEXT");
    surface
}
