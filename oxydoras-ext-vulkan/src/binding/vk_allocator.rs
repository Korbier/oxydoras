use std::ffi::c_void;
use std::ptr;

#[repr(C)]
#[derive(Debug)]
pub struct VkAllocationCallbacks {
    pub p_user_data: *mut c_void,
    pub pfn_allocation: VkAllocationFunction,
    pub pfn_reallocation: VkReallocationFunction,
    pub pfn_free: VkFreeFunction,
    pub pfn_internal_allocation: VkInternalAllocationNotification,
    pub pfn_internal_free: VkInternalFreeNotification,
}

impl Default for VkAllocationCallbacks {
    #[inline]
    fn default() -> Self {
        Self {
            p_user_data: ptr::null_mut(),
            pfn_allocation: VkAllocationFunction::default(),
            pfn_reallocation: VkReallocationFunction::default(),
            pfn_free: VkFreeFunction::default(),
            pfn_internal_allocation: VkInternalAllocationNotification::default(),
            pfn_internal_free: VkInternalFreeNotification::default(),
        }
    }
}

pub type VkAllocationFunction = Option<unsafe extern "system" fn(p_user_data: *mut c_void, size: usize, alignment: usize, allocation_scope: VkSystemAllocationScope) -> *mut c_void>;

pub type VkReallocationFunction = Option<unsafe extern "system" fn(p_user_data: *mut c_void, p_original: *mut c_void, size: usize, alignment: usize, allocation_scope: VkSystemAllocationScope) -> *mut c_void>;

pub type VkFreeFunction = Option<unsafe extern "system" fn(p_user_data: *mut c_void, p_memory: *mut c_void)>;

pub type VkInternalAllocationNotification = Option<unsafe extern "system" fn(p_user_data: *mut c_void, size: usize, allocation_type: VkInternalAllocationType, allocation_scope: VkSystemAllocationScope)>;

pub type VkInternalFreeNotification = Option<unsafe extern "system" fn(p_user_data: *mut c_void, size: usize, allocation_type: VkInternalAllocationType, allocation_scope: VkSystemAllocationScope)>;

#[repr(transparent)]
#[derive(Debug)]
pub struct VkSystemAllocationScope(pub(crate) i32);

#[repr(transparent)]
#[derive(Debug)]
pub struct VkInternalAllocationType(pub(crate) i32);
