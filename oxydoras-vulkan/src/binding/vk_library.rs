use libloading::Library;
use std::fmt::Display;
use std::ffi::CStr;

#[derive(Debug)]
pub struct VkLibrary {
    pub path: String,
    pub library: Library,
}

impl VkLibrary {
    
    pub fn new(path: &str) -> Result<VkLibrary, VkLoadError> {
        unsafe { Library::new(path) }
            .map(|library| VkLibrary { path: path.to_string(), library })
            .map_err(|source| VkLoadError::Library { path: path.to_string(), source })
    }

    pub(crate) unsafe fn get<T: Copy>(&self, name: &'static CStr) -> Result<T, VkLoadError> {
        unsafe { self.library.get::<T>(name.to_bytes_with_nul()) }
            .map(|symbol| *symbol)
            .map_err(|source| VkLoadError::Symbol { name, source })
    }

}

impl Display for VkLibrary {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "VkLibrary[path={}]", self.path)
    }
}

#[derive(Debug)]
pub enum VkLoadError {
    Library { path: String, source: libloading::Error },
    Symbol { name: &'static CStr, source: libloading::Error },
}

impl Display for VkLoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Library { path, .. } => write!(f, "bibliothèque Vulkan introuvable : {path}"),
            Self::Symbol { name, .. } => write!(f, "fonction Vulkan absente : {}", name.to_string_lossy()),
        }
    }
}
impl std::error::Error for VkLoadError {}
