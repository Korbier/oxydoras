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

/// Allows constructing a VkHandle from a raw pointer (e.g. returned by Vulkan FFI).
impl From<*mut u8> for VkHandle {
    fn from(raw: *mut u8) -> Self {
        VkHandle(raw)
    }
}

/// Allows constructing a VkHandle from a u64 (Vulkan handle representation on 64-bit platforms).
impl From<u64> for VkHandle {
    fn from(val: u64) -> Self {
        VkHandle(val as usize as *mut u8)
    }
}

/// Allows converting a VkHandle back to a u64 (e.g. for storing or comparing handles).
impl From<VkHandle> for u64 {
    fn from(handle: VkHandle) -> Self {
        handle.0 as usize as u64
    }
}
