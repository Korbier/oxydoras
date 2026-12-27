pub mod extension {

    use std::ffi::CStr;

    pub const KHR_SURFACE_NAME: &CStr = c"VK_KHR_surface";
    pub const KHR_SWAPCHAIN_EXTENSION_NAME: &CStr = c"VK_KHR_swapchain";
    pub const KHR_WIN32_SURFACE_NAME: &CStr = c"VK_KHR_win32_surface";
    pub const EXT_DEBUG_UTILS_NAME: &CStr = c"VK_EXT_debug_utils";
    pub const EXT_MEMORY_BUDGET_NAME: &CStr = c"VK_EXT_memory_budget";
    pub const EXT_DESCRIPTOR_INDEXING_NAME: &CStr = c"VK_EXT_descriptor_indexing";
}
