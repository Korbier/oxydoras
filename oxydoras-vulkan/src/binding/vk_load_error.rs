use std::ffi::CStr;
use std::fmt::Display;

#[derive(Debug)]
pub enum VkLoadError {
    Library { path: String, source: libloading::Error },
    Symbol { name: &'static CStr, source: libloading::Error },
    Command { name: &'static CStr },
}

impl Display for VkLoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Library { path, .. } => write!(f, "bibliothèque Vulkan introuvable : {path}"),
            Self::Symbol { name, .. } => write!(f, "fonction Vulkan absente : {}", name.to_string_lossy()),
            Self::Command { name } => write!(f, "commande Vulkan indisponible : {}", name.to_string_lossy()),
        }
    }
}
impl std::error::Error for VkLoadError {}
