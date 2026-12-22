use std::ffi::c_void;
use std::ptr;

#[repr(C)]
#[derive(Debug)]
pub struct AllocationCallbacks {
    pub p_user_data: *mut c_void,
    pub pfn_allocation: VkAllocationFunction,
    pub pfn_reallocation: VkReallocationFunction,
    pub pfn_free: VkFreeFunction,
    pub pfn_internal_allocation: VkInternalAllocationNotification,
    pub pfn_internal_free: VkInternalFreeNotification,
}

impl Default for AllocationCallbacks {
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

pub type VkAllocationFunction = Option<
    unsafe extern "system" fn(
        p_user_data: *mut c_void,
        size: usize,
        alignment: usize,
        allocation_scope: SystemAllocationScope,
    ) -> *mut c_void,
>;

pub type VkReallocationFunction = Option<
    unsafe extern "system" fn(
        p_user_data: *mut c_void,
        p_original: *mut c_void,
        size: usize,
        alignment: usize,
        allocation_scope: SystemAllocationScope,
    ) -> *mut c_void,
>;

pub type VkFreeFunction = Option<unsafe extern "system" fn(p_user_data: *mut c_void, p_memory: *mut c_void)>;

pub type VkInternalAllocationNotification = Option<
    unsafe extern "system" fn(
        p_user_data: *mut c_void,
        size: usize,
        allocation_type: InternalAllocationType,
        allocation_scope: SystemAllocationScope,
    ),
>;

pub type VkInternalFreeNotification = Option<
    unsafe extern "system" fn(
        p_user_data: *mut c_void,
        size: usize,
        allocation_type: InternalAllocationType,
        allocation_scope: SystemAllocationScope,
    ),
>;

#[repr(transparent)]
#[derive(Debug)]
pub struct SystemAllocationScope(pub(crate) i32);

#[repr(transparent)]
#[derive(Debug)]
pub struct InternalAllocationType(pub(crate) i32);
