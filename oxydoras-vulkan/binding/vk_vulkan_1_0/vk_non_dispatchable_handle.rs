use std::fmt::{Debug, Display, Formatter};
use std::{fmt, ptr};

#[repr(transparent)]
#[derive(Copy, PartialEq, Eq, Hash)]
pub struct VkNonDispatchableHandle(pub *mut u64);

unsafe impl Send for VkNonDispatchableHandle {}
unsafe impl Sync for VkNonDispatchableHandle {}

impl VkNonDispatchableHandle {

    pub(crate) fn raw_ptr(&self) -> *mut u64 {
        self.0
    }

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

/// Allows constructing a VkNonDispatchableHandle from a raw pointer.
impl From<*mut u64> for VkNonDispatchableHandle {
    fn from(raw: *mut u64) -> Self {
        VkNonDispatchableHandle(raw)
    }
}

/// Allows constructing a VkNonDispatchableHandle from a u64 (Vulkan non-dispatchable handle representation).
impl From<u64> for VkNonDispatchableHandle {
    fn from(val: u64) -> Self {
        VkNonDispatchableHandle(val as usize as *mut u64)
    }
}

/// Allows converting a VkNonDispatchableHandle back to a u64.
impl From<VkNonDispatchableHandle> for u64 {
    fn from(handle: VkNonDispatchableHandle) -> Self {
        handle.0 as usize as u64
    }
}
