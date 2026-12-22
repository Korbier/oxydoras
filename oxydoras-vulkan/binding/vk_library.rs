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

    pub fn get<T>(&self, symbol: &[u8]) -> libloading::Symbol<'_, T> {
        unsafe { self.library.get(symbol).expect("Failed to load symbol") }
    }
}

impl Display for VkLibrary {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "VkLibrary[path={}]", self.path)
    }
}
