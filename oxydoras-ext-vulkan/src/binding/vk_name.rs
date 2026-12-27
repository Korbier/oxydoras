use std::ffi::{CStr, c_char};
use std::fmt::{Debug, Formatter};
use std::marker::PhantomData;

/// Un nom de layer ou d'extension, comme Vulkan l'attend dans ses listes : l'adresse d'une chaîne C.
///
/// `'a` est la durée de vie de la chaîne : le compilateur refuse que le nom lui survive.
///
/// ```
/// # use oxydoras_ext_vulkan::binding::constants::layers::LAYER_KHRONOS_VALIDATION_NAME;
/// # use oxydoras_ext_vulkan::binding::{vk_name::VkName, vk_vulkan_1_0::vk_instance_create_info::VkInstanceCreateInfo};
/// let layers = [VkName::new(LAYER_KHRONOS_VALIDATION_NAME), VkName::new(c"VK_LAYER_autre")];
/// let info = VkInstanceCreateInfo::default().set_enabled_layer_names(&layers);
/// ```
///
/// Ceci ne compile pas, car la chaîne est détruite trop tôt :
///
/// ```compile_fail,E0597
/// # use oxydoras_ext_vulkan::binding::vk_name::VkName;
/// let nom;
/// {
///     let chaine = std::ffi::CString::new("VK_KHR_surface").unwrap();
///     nom = VkName::new(&chaine);
/// }
/// println!("{nom:?}");
/// ```
#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct VkName<'a> {
    name: *const c_char,
    _marker: PhantomData<&'a CStr>,
}

impl<'a> VkName<'a> {
    pub const fn new(name: &'a CStr) -> Self {
        Self { name: name.as_ptr(), _marker: PhantomData }
    }

    pub fn as_c_str(self) -> &'a CStr {
        // SAFETY: `name` vient d'un `&'a CStr`.
        unsafe { CStr::from_ptr(self.name) }
    }
}

impl<'a> From<&'a CStr> for VkName<'a> {
    fn from(name: &'a CStr) -> Self {
        Self::new(name)
    }
}

impl Debug for VkName<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        self.as_c_str().fmt(f)
    }
}

/// Lit un nom rempli par Vulkan dans un tableau de taille fixe. Vide si le zéro final manque.
pub(crate) fn read_name(name: &[c_char]) -> &CStr {
    // SAFETY: `c_char` et `u8` ont la même taille et acceptent tous les bits.
    let bytes = unsafe { std::slice::from_raw_parts(name.as_ptr().cast::<u8>(), name.len()) };
    CStr::from_bytes_until_nul(bytes).unwrap_or_default()
}
