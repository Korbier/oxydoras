use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_device_queue_create_info::VkDeviceQueueCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_flags::VkDeviceCreateFlags;
use crate::binding::vk_vulkan_1_0::vk_physical_device_features::VkPhysicalDeviceFeatures;
use std::ffi::{c_char, c_void};
use std::marker::PhantomData;
use std::ptr;
use crate::binding::vk_chain::{VkExtends, chain_next};

/// `'a` est la durée de vie des données pointées : les setters n'en gardent que l'adresse, et le compilateur
/// refuse que la structure leur survive.
///
/// Pour les listes de noms, seul le tableau est surveillé. Ses `*const c_char` sont des pointeurs bruts : les
/// chaînes doivent rester en vie jusqu'à la création (sans souci avec des constantes `c"..."`).
#[repr(C)]
#[derive(Debug)]
pub struct VkDeviceCreateInfo<'a> {
    pub s_type: VkInfoStructureType,
    p_next: *const c_void,
    pub flags: VkDeviceCreateFlags,
    queue_create_info_count: u32,
    p_queue_create_infos: *const VkDeviceQueueCreateInfo<'a>,
    enabled_layer_count: u32,                     //Deprecated and ignored
    pp_enabled_layer_names: *const *const c_char, //Deprecated and ignored
    enabled_extension_count: u32,
    pp_enabled_extension_names: *const *const c_char,
    p_enabled_features: *const VkPhysicalDeviceFeatures,
    _marker: PhantomData<&'a ()>,
}

impl<'a> VkDeviceCreateInfo<'a> {
    pub fn queue_create_infos(mut self, queue_create_infos: &'a [VkDeviceQueueCreateInfo<'a>]) -> Self {
        self.queue_create_info_count = queue_create_infos.len() as _;
        self.p_queue_create_infos = queue_create_infos.as_ptr();
        self
    }

    pub fn enabled_extension_names(mut self, names: &'a [*const c_char]) -> Self {
        self.enabled_extension_count = names.len() as _;
        self.pp_enabled_extension_names = names.as_ptr();
        self
    }

    pub fn enabled_features(mut self, features: &'a VkPhysicalDeviceFeatures) -> Self {
        self.p_enabled_features = features;
        self
    }

    /// Ajoute une extension à la chaîne `p_next`.
    pub fn push_next<T: VkExtends<Self>>(mut self, next: &'a mut T) -> Self {
        self.p_next = chain_next::<Self, T>(self.p_next, next);
        self
    }
}

impl Default for VkDeviceCreateInfo<'_> {
    fn default() -> Self {
        VkDeviceCreateInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_DEVICE_CREATE_INFO,
            p_next: ptr::null(),
            flags: VkDeviceCreateFlags::default(),
            queue_create_info_count: 0,
            p_queue_create_infos: ptr::null(),
            enabled_layer_count: 0,
            pp_enabled_layer_names: ptr::null(),
            enabled_extension_count: 0,
            pp_enabled_extension_names: ptr::null(),
            p_enabled_features: ptr::null(),
            _marker: PhantomData,
        }
    }
}
