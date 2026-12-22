use crate::binding::vk_vulkan_1_0::vk_application_info::VkApplicationInfo;
use crate::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use crate::binding::vk_vulkan_1_0::vk_flags::VkInstanceCreateFlags;
use std::ffi::{c_char, c_void};
use std::fmt::{Debug, Formatter};
use std::marker::PhantomData;
use std::ptr;
use crate::binding::vk_chain::{VkExtends, chain_next};

/// `'a` est la durée de vie des données pointées : les setters n'en gardent que l'adresse, et le compilateur
/// refuse que la structure leur survive.
///
/// Pour les listes de noms, seul le tableau est surveillé. Ses `*const c_char` sont des pointeurs bruts : les
/// chaînes doivent rester en vie jusqu'à la création (sans souci avec des constantes `c"..."`).
#[repr(C)]
pub struct VkInstanceCreateInfo<'a> {
    pub s_type: VkInfoStructureType,
    p_next: *const c_void,
    pub flags: VkInstanceCreateFlags,
    p_application_info: *const VkApplicationInfo<'a>,
    enabled_layer_count: u32,
    pp_enabled_layer_names: *const *const c_char,
    enabled_extension_count: u32,
    pp_enabled_extension_names: *const *const c_char,
    _marker: PhantomData<&'a ()>,
}

impl Debug for VkInstanceCreateInfo<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let _ = writeln!(f, "InstanceCreateInfo:");
        let _ = writeln!(f, ". enabled_layer_count: {:?}", self.enabled_layer_count);
        let _ = writeln!(
            f,
            ". pp_enabled_layer_names: {:?}",
            self.pp_enabled_layer_names
        );
        let _ = writeln!(
            f,
            ". enabled_extension_count: {:?}",
            self.enabled_extension_count
        );
        writeln!(
            f,
            ". pp_enabled_extension_names: {:?}",
            self.pp_enabled_extension_names
        )
    }
}

impl<'a> VkInstanceCreateInfo<'a> {
    pub fn application_info(mut self, application_info: &'a VkApplicationInfo<'a>) -> Self {
        self.p_application_info = application_info;
        self
    }

    pub fn set_enabled_layer_names(mut self, names: &'a [*const c_char]) -> Self {
        self.enabled_layer_count = names.len() as _;
        self.pp_enabled_layer_names = names.as_ptr();
        self
    }

    pub fn set_enabled_extension_names(mut self, names: &'a [*const c_char]) -> Self {
        self.enabled_extension_count = names.len() as _;
        self.pp_enabled_extension_names = names.as_ptr();
        self
    }

    /// Ajoute une extension à la chaîne `p_next`.
    pub fn push_next<T: VkExtends<Self>>(mut self, next: &'a mut T) -> Self {
        self.p_next = chain_next::<Self, T>(self.p_next, next);
        self
    }
}

impl Default for VkInstanceCreateInfo<'_> {
    fn default() -> Self {
        VkInstanceCreateInfo {
            s_type: VkInfoStructureType::VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO,
            p_next: ptr::null(),
            flags: VkInstanceCreateFlags::default(),
            p_application_info: ptr::null(),
            enabled_layer_count: u32::default(),
            pp_enabled_layer_names: ptr::null(),
            enabled_extension_count: u32::default(),
            pp_enabled_extension_names: ptr::null(),
            _marker: PhantomData,
        }
    }
}
