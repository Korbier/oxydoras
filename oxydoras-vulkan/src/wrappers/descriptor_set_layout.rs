use crate::binding::vk_vulkan::VkVulkan;
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::binding::vk_vulkan_1_0::vk_descriptor_set_layout_binding::VkDescriptorSetLayoutBinding;
use crate::binding::vk_vulkan_1_0::vk_descriptor_set_layout_create_info::VkDescriptorSetLayoutCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_flags::VkDescriptorSetLayoutCreateFlags;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_2::vk_descriptor_set_layout_binding_flags_create_info::VkDescriptorSetLayoutBindingFlagsCreateInfo;
use crate::binding::vk_vulkan_1_2::vk_flags::VkDescriptorBindingFlags;
use crate::errors::vk_error::VkError;
use crate::wrappers::device::Device;
use std::cell::Cell;

#[derive(Debug, Default, Clone)]
pub struct DescriptorSetLayout {
    pub(crate) vk_handle: Cell<VkNonDispatchableHandle>,
    pub(crate) bindings: Vec<VkDescriptorSetLayoutBinding>,
}

/// Wrapper pattern
///
/// new(...)
///     Creates the Vulkan object.
///
/// handle()
///     Returns the underlying Vulkan handle.
///
/// destroy(...)
///     Releases the Vulkan resource.
impl DescriptorSetLayout {

    pub fn new(vk_vulkan: &VkVulkan, vk_device: &Device, bindings: &[VkDescriptorSetLayoutBinding]) -> Result<Self, VkError> {

        let mut descriptor_set_layout = DescriptorSetLayout::default();
        descriptor_set_layout.bindings = bindings.to_vec();

        let create_info = VkDescriptorSetLayoutCreateInfo {
            binding_count: bindings.len() as u32,
            p_bindings: bindings.as_ptr(),
            ..Default::default()
        };

        let result = vk_vulkan.vk_vulkan_1_0.vk_create_descriptor_set_layout(&vk_device.vk_handle, &create_info, descriptor_set_layout.vk_handle.get_mut());

        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        Ok(descriptor_set_layout)

    }

    pub fn bindless(vk_vulkan: &VkVulkan, vk_device: &Device, bindings: &[VkDescriptorSetLayoutBinding]) -> Result<Self, VkError> {

        let mut descriptor_set_layout = DescriptorSetLayout::default();
        descriptor_set_layout.bindings = bindings.to_vec();

        let binding_flags = vec![
            VkDescriptorBindingFlags::VK_DESCRIPTOR_BINDING_PARTIALLY_BOUND_BIT | VkDescriptorBindingFlags::VK_DESCRIPTOR_BINDING_UPDATE_AFTER_BIND_BIT; bindings.len()
        ];

        let mut layout_flags_create_info = VkDescriptorSetLayoutBindingFlagsCreateInfo {
            binding_count: binding_flags.len() as u32,
            binding_flags: binding_flags.as_ptr(),
            ..Default::default()
        };

        let mut create_info = VkDescriptorSetLayoutCreateInfo {
            flags: VkDescriptorSetLayoutCreateFlags::VK_DESCRIPTOR_SET_LAYOUT_CREATE_UPDATE_AFTER_BIND_POOL_BIT,
            binding_count: bindings.len() as u32,
            p_bindings: bindings.as_ptr(),
            ..Default::default()
        };
        create_info.p_next = &mut layout_flags_create_info as *const _ as *mut core::ffi::c_void;

        let result = vk_vulkan.vk_vulkan_1_0.vk_create_descriptor_set_layout(&vk_device.vk_handle, &create_info, descriptor_set_layout.vk_handle.get_mut());

        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        Ok(descriptor_set_layout)

    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle.get()
    }

    /// Idempotent : un appel sur un layout deja detruit est un no-op, ce qui evite un
    /// double-free / use-after-free si `destroy` est appele plusieurs fois.
    pub fn destroy(&self, vk_vulkan: &VkVulkan, vk_device: &Device) {
        if self.vk_handle.get().is_null() {
            panic!("DescriptorSetLayout already destroyed or not initialized");
        }
        vk_vulkan.vk_vulkan_1_0.vk_destroy_descriptor_set_layout(&vk_device.vk_handle, self.vk_handle.get());
        self.vk_handle.set(VkNonDispatchableHandle::null());
    }


}

impl DescriptorSetLayout {

    pub fn bindings(&self) -> &[VkDescriptorSetLayoutBinding] {
        &self.bindings
    }

    pub fn get_binding(&self, binding_number: u32) -> Option<&VkDescriptorSetLayoutBinding> {
        self.bindings.iter().find(|b| b.binding == binding_number)
    }

}