use crate::binding::vk_device_fn::VkDeviceFn;
use crate::binding::vk_loader::VkLoader;
use crate::binding::vk_load_error::VkLoadError;
use crate::binding::vk_vulkan_1_0::vk_constants::VkFrontFace;
use crate::binding::vk_vulkan_1_0::vk_flags::VkCullModeFlags;
use crate::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_3::vk_flags::VkPipelineStageFlags2;
use crate::binding::vk_vulkan_1_3::vk_rendering_info::VkRenderingInfo;

#[derive(Debug)]
pub struct VkVulkan13 {
    vk_cmd_begin_rendering: VkDeviceFn<VkCmdBeginRendering>,
    vk_cmd_end_rendering: VkDeviceFn<VkCmdEndRendering>,
    vk_cmd_set_cull_mode: VkDeviceFn<VkCmdSetCullMode>,
    vk_cmd_set_front_face: VkDeviceFn<VkCmdSetFrontFace>,
    vk_cmd_write_timestamp_2: VkDeviceFn<VkCmdWriteTimestamp2>,
}

impl VkVulkan13 {
    pub(crate) fn new(loader: &VkLoader) -> Result<Self, VkLoadError> {
        // SAFETY: chaque type est la signature de la fonction demandée.
        Ok(Self {
            vk_cmd_begin_rendering: unsafe { loader.get_device(c"vkCmdBeginRendering")? },
            vk_cmd_end_rendering: unsafe { loader.get_device(c"vkCmdEndRendering")? },
            vk_cmd_set_cull_mode: unsafe { loader.get_device(c"vkCmdSetCullMode")? },
            vk_cmd_set_front_face: unsafe { loader.get_device(c"vkCmdSetFrontFace")? },
            vk_cmd_write_timestamp_2: unsafe { loader.get_device(c"vkCmdWriteTimestamp2")? },
        })
    }
}

type VkCmdBeginRendering = unsafe extern "system" fn(command_buffer: *const u8, p_rendering_info: *const VkRenderingInfo);

type VkCmdEndRendering = unsafe extern "system" fn(command_buffer: *const u8);

type VkCmdSetCullMode = unsafe extern "system" fn(command_buffer: *const u8, cull_mode: VkCullModeFlags);

type VkCmdSetFrontFace = unsafe extern "system" fn(command_buffer: *const u8, front_face: VkFrontFace);

type VkCmdWriteTimestamp2 = unsafe extern "system" fn(command_buffer: *const u8, stage: VkPipelineStageFlags2, query_pool: VkNonDispatchableHandle, query: u32);

// SAFETY (tous les appels de ce bloc) : chaque fonction vient de `new`, avec sa signature, et la bibliothèque reste
// chargée tant que `VkVulkan` existe. Les pointeurs viennent de références ou de slices valides pendant l'appel. La
// validité des handles et l'ordre des appels sont garantis par l'appelant : voir `# Safety` sur chaque fonction.
impl VkVulkan13 {
    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdBeginRendering.html>"]
    /// # Safety
    /// `command_buffer` est en cours d'enregistrement. Les objets cités existent jusqu'à ce que le GPU ait exécuté la commande.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_cmd_begin_rendering(&self, command_buffer: &VkHandle, p_rendering_info: &VkRenderingInfo) {
        unsafe { (self.vk_cmd_begin_rendering)(command_buffer.raw_ptr(), p_rendering_info) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdEndRendering.html>"]
    /// # Safety
    /// `command_buffer` est en cours d'enregistrement, dans un rendu ouvert par `vk_cmd_begin_rendering`.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_cmd_end_rendering(&self, command_buffer: &VkHandle) {
        unsafe { (self.vk_cmd_end_rendering)(command_buffer.raw_ptr()) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdSetCullMode.html>"]
    /// # Safety
    /// `command_buffer` est en cours d'enregistrement. Le pipeline lié au moment du dessin a déclaré l'état dynamique `VK_DYNAMIC_STATE_CULL_MODE`.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_cmd_set_cull_mode(&self, command_buffer: &VkHandle, cull_mode: VkCullModeFlags) {
        unsafe { (self.vk_cmd_set_cull_mode)(command_buffer.raw_ptr(), cull_mode) }
    }

    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdSetFrontFace.html>"]
    /// # Safety
    /// `command_buffer` est en cours d'enregistrement. Le pipeline lié au moment du dessin a déclaré l'état dynamique `VK_DYNAMIC_STATE_FRONT_FACE`.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_cmd_set_front_face(&self, command_buffer: &VkHandle, front_face: VkFrontFace) {
        unsafe { (self.vk_cmd_set_front_face)(command_buffer.raw_ptr(), front_face) }
    }

    /// Demande la fonctionnalité `synchronization2`, voir `VkPhysicalDeviceSynchronization2Features`.
    #[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdWriteTimestamp2.html>"]
    /// # Safety
    /// `command_buffer` est en cours d'enregistrement. Les objets cités existent jusqu'à ce que le GPU ait exécuté la commande.
    ///
    /// Voir aussi le [contrat commun](crate::binding#contrat-commun).
    pub unsafe fn vk_cmd_write_timestamp_2(&self, command_buffer: &VkHandle, stage: VkPipelineStageFlags2, query_pool: VkNonDispatchableHandle, first_query: u32) {
        unsafe { (self.vk_cmd_write_timestamp_2)(command_buffer.raw_ptr(), stage, query_pool, first_query) }
    }
}
