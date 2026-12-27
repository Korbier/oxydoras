use std::fmt::{Debug, Display, Formatter};
use std::{fmt, ptr};

#[repr(transparent)]
#[derive(Copy, PartialEq, Eq, Hash)]
pub struct VkNonDispatchableHandle(pub *mut u64);

// SAFETY: ce n'est qu'un identifiant, jamais déréférencé. L'accès simultané à l'objet reste à synchroniser, comme
// Vulkan le demande.
unsafe impl Send for VkNonDispatchableHandle {}
unsafe impl Sync for VkNonDispatchableHandle {}

impl VkNonDispatchableHandle {
    pub fn null() -> Self {
        VkNonDispatchableHandle(ptr::null_mut())
    }

    pub fn from(raw: *mut u64) -> Self {
        VkNonDispatchableHandle(raw)
    }

    pub fn is_null(&self) -> bool {
        self.0.is_null()
    }
}

impl Default for VkNonDispatchableHandle {
    fn default() -> Self {
        VkNonDispatchableHandle::null()
    }
}

impl Debug for VkNonDispatchableHandle {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.0, f)
    }
}

impl Clone for VkNonDispatchableHandle {
    fn clone(&self) -> Self {
        *self
    }
}

impl Display for VkNonDispatchableHandle {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "VkNonDispatchableHandle[{:?}]", self.0)
    }
}

/// Depuis le pointeur brut donné par Vulkan.
impl From<*mut u64> for VkNonDispatchableHandle {
    fn from(raw: *mut u64) -> Self {
        VkNonDispatchableHandle(raw)
    }
}

/// Depuis la valeur du handle sur 64 bits.
impl From<u64> for VkNonDispatchableHandle {
    fn from(val: u64) -> Self {
        VkNonDispatchableHandle(val as usize as *mut u64)
    }
}

/// La valeur du handle sur 64 bits, pour le ranger ou le comparer.
impl From<VkNonDispatchableHandle> for u64 {
    fn from(handle: VkNonDispatchableHandle) -> Self {
        handle.0 as usize as u64
    }
}
