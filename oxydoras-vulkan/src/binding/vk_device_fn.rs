use std::ffi::CStr;
use std::ops::Deref;

/// Une fonction de device, qui s'appelle comme la fonction qu'elle contient.
///
/// En debug, le premier appel qui passe par le relais du loader émet un avertissement `tracing`. En
/// release, il ne reste que l'adresse de la fonction.
#[derive(Debug)]
pub(crate) struct VkDeviceFn<T> {
    function: T,
    #[cfg(debug_assertions)]
    relayed: Option<&'static CStr>,
}

impl<T> VkDeviceFn<T> {

    /// La fonction vient du device lui-même.
    pub(crate) fn direct(function: T) -> Self {
        Self {
            function,
            #[cfg(debug_assertions)]
            relayed: None,
        }
    }

    /// La fonction vient de la bibliothèque et passe par le relais du loader.
    pub(crate) fn relayed(function: T, _name: &'static CStr) -> Self {
        Self {
            function,
            #[cfg(debug_assertions)]
            relayed: Some(_name),
        }
    }

}

/// Appeler `(self.vk_cmd_draw)(...)` passe par ici : c'est donc à l'appel que l'avertissement est émis.
impl<T> Deref for VkDeviceFn<T> {
    type Target = T;

    #[inline(always)]
    fn deref(&self) -> &T {
        #[cfg(debug_assertions)]
        if let Some(name) = self.relayed {
            warn_relayed(name);
        }
        &self.function
    }
}

#[cfg(debug_assertions)]
fn warn_relayed(name: &CStr) {
    static WARNED: std::sync::Once = std::sync::Once::new();
    WARNED.call_once(|| {
        tracing::warn!(
            "{} passe par le relais du loader Vulkan. Après vk_create_device, utiliser le VkVulkan renvoyé \
             par `for_device` pour appeler le pilote directement. (Signalé une seule fois, en debug.)",
            name.to_string_lossy()
        );
    });
}
