use std::sync::Arc;
use crate::binding::vk_vulkan_1_0::vk_constants::{VkBorderColor, VkCompareOp, VkFilter, VkResult, VkSamplerAddressMode, VkSamplerMipmapMode};
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_sampler_create_info::VkSamplerCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_types::VkBool32;
use crate::errors::vk_error::VkError;
use crate::wrappers::device::RawDevice;

/// Par défaut : filtrage linéaire, texture répétée, tous les niveaux de mipmap, ni anisotropie ni comparaison.
#[derive(Debug, Clone, Copy)]
pub struct RawSamplerDescription {
    /// Quand la texture est agrandie à l'écran.
    pub mag_filter: VkFilter,
    /// Quand elle est réduite.
    pub min_filter: VkFilter,
    /// Entre deux niveaux de mipmap.
    pub mipmap_mode: VkSamplerMipmapMode,

    /// Ce qui est lu hors de la texture, sur chaque axe.
    pub address_mode_u: VkSamplerAddressMode,
    pub address_mode_v: VkSamplerAddressMode,
    pub address_mode_w: VkSamplerAddressMode,
    /// Sert seulement avec `CLAMP_TO_BORDER`.
    pub border_color: VkBorderColor,

    /// Garde nettes les textures vues de biais. Le device doit avoir activé `sampler_anisotropy`, et la valeur ne dépasse
    /// pas `max_sampler_anisotropy`, dans les limites du GPU.
    pub max_anisotropy: Option<f32>,

    /// Compare la valeur lue au lieu de la renvoyer, par exemple pour une ombre.
    pub compare_op: Option<VkCompareOp>,

    pub mip_lod_bias: f32,
    pub min_lod: f32,
    pub max_lod: f32,
}

impl Default for RawSamplerDescription {
    fn default() -> Self {
        Self {
            mag_filter: VkFilter::VK_FILTER_LINEAR,
            min_filter: VkFilter::VK_FILTER_LINEAR,
            mipmap_mode: VkSamplerMipmapMode::VK_SAMPLER_MIPMAP_MODE_LINEAR,
            address_mode_u: VkSamplerAddressMode::VK_SAMPLER_ADDRESS_MODE_REPEAT,
            address_mode_v: VkSamplerAddressMode::VK_SAMPLER_ADDRESS_MODE_REPEAT,
            address_mode_w: VkSamplerAddressMode::VK_SAMPLER_ADDRESS_MODE_REPEAT,
            border_color: VkBorderColor::VK_BORDER_COLOR_FLOAT_OPAQUE_BLACK,
            max_anisotropy: None,
            compare_op: None,
            mip_lod_bias: 0.0,
            min_lod: 0.0,
            max_lod: f32::MAX,
        }
    }
}

#[derive(Debug)]
pub struct RawSampler {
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
impl RawSampler {
    pub fn new(device: &Arc<RawDevice>, description: &RawSamplerDescription) -> Result<Self, VkError> {
        let create_infos = VkSamplerCreateInfo::default()
            .mag_filter(description.mag_filter)
            .min_filter(description.min_filter)
            .mipmap_mode(description.mipmap_mode)
            .address_mode_u(description.address_mode_u)
            .address_mode_v(description.address_mode_v)
            .address_mode_w(description.address_mode_w)
            .border_color(description.border_color)
            .anisotropy_enable(VkBool32::from_bool(description.max_anisotropy.is_some()))
            .max_anisotropy(description.max_anisotropy.unwrap_or(1.0))
            .compare_enable(VkBool32::from_bool(description.compare_op.is_some()))
            .compare_op(description.compare_op.unwrap_or(VkCompareOp::VK_COMPARE_OP_ALWAYS))
            .mip_lod_bias(description.mip_lod_bias)
            .min_lod(description.min_lod)
            .max_lod(description.max_lod);

        let mut vk_handle = VkNonDispatchableHandle::default();
        // SAFETY: le device est valide, et la description ne contient que des données qui vivent jusqu'à la fin de l'appel.
        let result = unsafe { device.vulkan().v1_0().vk_create_sampler(&device.vk_handle, &create_infos, &mut vk_handle) };
        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        Ok(Self { vk_handle, device: Arc::clone(device) })
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle
    }
}

impl Drop for RawSampler {
    fn drop(&mut self) {
        // SAFETY: le handle vient de `new`, et `Drop` ne passe qu'une fois. Le GPU ne doit plus s'en servir : voir `wrappers`.
        unsafe { self.device.vulkan().v1_0().vk_destroy_sampler(&self.device.vk_handle, self.vk_handle) };
    }
}
