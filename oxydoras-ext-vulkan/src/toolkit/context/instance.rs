use std::ffi::CStr;
use std::sync::Arc;
use crate::binding::constants::extensions::extension::EXT_DEBUG_UTILS_NAME;
use crate::binding::constants::layers::LAYER_KHRONOS_VALIDATION_NAME;
use crate::binding::constants::versions::VK_VERSION_1_3;
use crate::binding::make_api_version;
use crate::binding::vk_name::VkName;
use crate::binding::vk_vulkan::VkVulkan;
use crate::errors::vk_error::VkError;
use crate::wrappers::{RawDebugger, RawInstance, RawInstanceDescription};

pub use crate::wrappers::{RawDebuggerCallback as DebuggerCallback, RawDebuggerDescription as DebuggerDescription};

#[derive(Debug, Default, Clone, Copy)]
pub struct InstanceDescription<'a> {
    pub application_name: &'a CStr,
    pub application_version: u32,

    /// Aucune pour un programme sans fenêtre. `Instance` ajoute celle dont `debugger` a besoin.
    pub extensions: &'a [VkName<'a>],

    /// Pendant le développement, `Some(DebuggerDescription::default())` active les validation layers et envoie leurs messages à
    /// `tracing`. Il leur faut le SDK Vulkan : laisser `None` dans un programme distribué, ou vérifier avec
    /// [`Instance::has_validation_layers`], sinon il ne démarre que sur les PC qui l'ont.
    pub debugger: Option<DebuggerDescription>,
}

/// Le point de départ de Vulkan 1.3. Avec une fenêtre, [`Context`](crate::toolkit::context::Context) la crée. Sans fenêtre, par
/// exemple dans un test, la donner à [`DeviceSelector::select`](crate::toolkit::context::device_selector::DeviceSelector::select).
///
/// Chaque objet garde l'instance de Vulkan en vie, mais le debugger s'arrête avec `Instance` : la détruire en dernier pour ne
/// manquer aucun message.
#[derive(Debug)]
pub struct Instance {
    // Détruit avant l'instance, qui signale elle-même les messages de sa destruction.
    raw_debugger: Option<RawDebugger>,
    raw_instance: Arc<RawInstance>,
}

impl Instance {
    pub fn new(vk_vulkan: &VkVulkan, description: &InstanceDescription) -> Result<Self, VkError> {
        let mut enabled_extension = description.extensions.to_vec();
        let mut enabled_layers = Vec::new();
        if description.debugger.is_some() {
            enabled_extension = with_extension(&enabled_extension, EXT_DEBUG_UTILS_NAME);
            enabled_layers.push(VkName::new(LAYER_KHRONOS_VALIDATION_NAME));
        }

        let raw_description = RawInstanceDescription {
            enabled_extension,
            enabled_layers,
            application_name: description.application_name,
            application_version: description.application_version,
            engine_name: c"oxydoras",
            engine_version: make_api_version(0, 0, 1, 0),
            api_version: VK_VERSION_1_3,
            debugger: description.debugger,
        };
        let raw_instance = Arc::new(RawInstance::new(vk_vulkan, &raw_description)?);
        // Juste après l'instance, pour recevoir les messages de tout ce qui suit.
        let raw_debugger = description.debugger.as_ref().map(|debugger| RawDebugger::new(&raw_instance, debugger)).transpose()?;

        Ok(Self { raw_debugger, raw_instance })
    }

    /// Les validation layers sont-elles installées ? Sinon, `new` échoue quand `debugger` est demandé.
    pub fn has_validation_layers(vk_vulkan: &VkVulkan) -> Result<bool, VkError> {
        Ok(vk_vulkan.v1_0().vk_enumerate_instance_layer_properties()?.iter().any(|layer| layer.name() == LAYER_KHRONOS_VALIDATION_NAME))
    }

    pub fn raw(&self) -> &Arc<RawInstance> {
        &self.raw_instance
    }

    pub fn raw_debugger(&self) -> Option<&RawDebugger> {
        self.raw_debugger.as_ref()
    }
}

/// Ajoute une extension, sauf si l'appelant l'a déjà demandée.
pub(super) fn with_extension<'a>(extensions: &[VkName<'a>], added: &'static CStr) -> Vec<VkName<'a>> {
    let mut extensions = extensions.to_vec();
    if !extensions.iter().any(|extension| extension.as_c_str() == added) {
        extensions.push(VkName::new(added));
    }
    extensions
}
