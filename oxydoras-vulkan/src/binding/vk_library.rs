use libloading::Library;
use std::fmt::Display;

#[derive(Debug)]
pub struct VkLibrary {
    pub path: String,
    pub library: Library,
}

impl VkLibrary {
    
    pub fn new(path: &str) -> Option<VkLibrary> {
        unsafe { Library::new(path) }
            .map(|library| VkLibrary { path: path.to_string(), library })
            .ok()
    }

    pub(crate) unsafe fn get<T: Copy>(&self, symbol: &CStr) -> Result<T, libloading::Error> {
        unsafe { self.library.get::<T>(symbol.to_bytes_with_nul()) }.map(|s| *s)
    }

}

impl Display for VkLibrary {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "VkLibrary[path={}]", self.path)
    }
}
