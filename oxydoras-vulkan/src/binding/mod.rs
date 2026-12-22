use std::ptr;
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;

pub mod constants;
pub mod vk_load_error;
pub mod vk_library;
pub mod vk_vulkan;
pub mod vk_allocator;
pub mod vk_chain;
pub mod vk_extension;

pub mod vk_vulkan_1_0;
pub mod vk_vulkan_1_1;
pub mod vk_vulkan_1_2;
pub mod vk_vulkan_1_3;
pub mod vk_vulkan_1_4;

mod vk_loader;
mod vk_device_fn;

pub type VkVoidResult = Option<unsafe extern "system" fn()>;

pub const fn make_api_version(variant: u32, major: u32, minor: u32, patch: u32) -> u32 {
    ((variant) << 29) | ((major) << 22) | ((minor) << 12) | (patch)
}

pub fn two_step_call<T: Default + Clone>(f: impl Fn(&mut u32, *mut T) -> VkResult,) -> Result<Vec<T>, VkResult> {

    let mut count: u32 = u32::default();
    f(&mut count, ptr::null_mut());

    let mut data: Vec<T> = vec![T::default(); count as usize];
    let err_code = f(&mut count, data.as_mut_ptr());

    if err_code != VkResult::VK_INCOMPLETE {
        Ok(data)
    } else {
        Err(err_code)
    }

}

pub fn two_step_call_void<T: Default + Clone>(f: impl Fn(&mut u32, *mut T) -> VkVoidResult,) -> Result<Vec<T>, VkResult> {

    let mut count: u32 = u32::default();
    f(&mut count, ptr::null_mut());

    let mut data: Vec<T> = vec![T::default(); count as usize];
    f(&mut count, data.as_mut_ptr());

    Ok(data)

}

