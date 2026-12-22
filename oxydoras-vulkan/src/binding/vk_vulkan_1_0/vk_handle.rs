use std::fmt::{Debug, Display, Formatter};
use std::{fmt, ptr};

#[repr(transparent)]
#[derive(Copy, PartialEq, Eq, Hash)]
pub struct VkHandle(pub *mut u8);

pub trait VkHandleProxyTrait {
    fn from(vk_handle: VkHandle) -> Self;
}

impl VkHandle {
    pub(crate) fn raw_ptr(&self) -> *mut u8 {
        self.0
    }

    pub fn null() -> Self {
        VkHandle(ptr::null_mut())
    }

    pub fn from(raw: *mut u8) -> Self {
        VkHandle(raw)
    }

    pub fn is_null(&self) -> bool {
        self.0.is_null()
    }
}

impl Default for VkHandle {
    fn default() -> Self {
        VkHandle(ptr::null_mut())
    }
}

impl Debug for VkHandle {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.0, f)
    }
}

impl Clone for VkHandle {
    fn clone(&self) -> Self {
        *self
    }
}

impl Display for VkHandle {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "VkHandle[{:?}]", self.0)
    }
}

/// Depuis le pointeur brut donné par Vulkan.
impl From<*mut u8> for VkHandle {
    fn from(raw: *mut u8) -> Self {
        VkHandle(raw)
    }
}

/// Depuis la valeur du handle sur 64 bits.
impl From<u64> for VkHandle {
    fn from(val: u64) -> Self {
        VkHandle(val as usize as *mut u8)
    }
}

/// La valeur du handle sur 64 bits, pour le ranger ou le comparer.
impl From<VkHandle> for u64 {
    fn from(handle: VkHandle) -> Self {
        handle.0 as usize as u64
    }
}
