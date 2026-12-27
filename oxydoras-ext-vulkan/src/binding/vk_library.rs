use libloading::Library;
use std::fmt::Display;
use std::ffi::CStr;
use crate::binding::vk_load_error::VkLoadError;

#[derive(Debug)]
pub struct VkLibrary {
    pub path: String,
    pub library: Library,
}

impl VkLibrary {
    /// Charge le Vulkan installé sur la machine : c'est ce qu'il faut à une application.
    ///
    /// Sous Windows, seul `System32` est consulté. Une fausse `vulkan-1.dll` posée à côté du programme n'est donc pas
    /// chargée.
    pub fn system() -> Result<VkLibrary, VkLoadError> {
        #[cfg(windows)]
        let (path, library) = {
            use libloading::os::windows::{LOAD_LIBRARY_SEARCH_SYSTEM32, Library};

            // SAFETY: c'est la bibliothèque du système. On lui fait confiance comme au reste de Windows.
            ("vulkan-1.dll", unsafe { Library::load_with_flags("vulkan-1.dll", LOAD_LIBRARY_SEARCH_SYSTEM32) }.map(Into::into))
        };

        // SAFETY: c'est la bibliothèque du système, cherchée dans les dossiers qu'il a configurés.
        #[cfg(not(windows))]
        let (path, library) = ("libvulkan.so.1", unsafe { Library::new("libvulkan.so.1") });

        Self::from_result(path, library)
    }

    /// Charge une autre bibliothèque, par exemple pour essayer une autre version de Vulkan.
    ///
    /// Avec un nom sans dossier, Windows cherche d'abord à côté du programme : préférer un chemin complet.
    ///
    /// # Safety
    /// Charger une bibliothèque exécute son code. Elle doit être de confiance, et ses fonctions doivent avoir les
    /// signatures de Vulkan.
    pub unsafe fn new(path: &str) -> Result<VkLibrary, VkLoadError> {
        // SAFETY: garanti par l'appelant.
        Self::from_result(path, unsafe { Library::new(path) })
    }

    fn from_result(path: &str, library: Result<Library, libloading::Error>) -> Result<VkLibrary, VkLoadError> {
        let path = path.to_string();
        match library {
            Ok(library) => Ok(VkLibrary { path, library }),
            Err(source) => Err(VkLoadError::Library { path, source }),
        }
    }

    /// Charge une fonction exportée par la bibliothèque.
    ///
    /// # Safety
    /// `T` doit être la signature exacte de `name`, et la valeur renvoyée ne doit pas servir après la
    /// fermeture de la bibliothèque.
    pub(crate) unsafe fn get<T: Copy>(&self, name: &'static CStr) -> Result<T, VkLoadError> {
        // SAFETY: garanti par l'appelant.
        unsafe { self.library.get::<T>(name.to_bytes_with_nul()) }.map(|symbol| *symbol).map_err(|source| VkLoadError::Symbol { name, source })
    }
}

impl Display for VkLibrary {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "VkLibrary[path={}]", self.path)
    }
}
