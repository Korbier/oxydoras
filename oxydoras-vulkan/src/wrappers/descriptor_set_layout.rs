use crate::binding::vk_vulkan::VkVulkan;
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::binding::vk_vulkan_1_0::vk_descriptor_set_layout_binding::VkDescriptorSetLayoutBinding;
use crate::binding::vk_vulkan_1_0::vk_descriptor_set_layout_create_info::VkDescriptorSetLayoutCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_flags::VkDescriptorSetLayoutCreateFlags;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_2::vk_descriptor_set_layout_binding_flags_create_info::VkDescriptorSetLayoutBindingFlagsCreateInfo;
use crate::binding::vk_vulkan_1_2::vk_flags::VkDescriptorBindingFlags;
use crate::errors::vk_error::VkError;
use crate::wrappers::device::RawDevice;
use std::cell::Cell;

#[derive(Debug, Default, Clone)]
pub struct RawDescriptorSetLayout {
    pub(crate) vk_handle: Cell<VkNonDispatchableHandle>,
    pub(crate) bindings: Vec<VkDescriptorSetLayoutBinding<'static>>,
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
impl RawDescriptorSetLayout {
    pub fn new(vk_vulkan: &VkVulkan, vk_device: &RawDevice, bindings: &[VkDescriptorSetLayoutBinding<'static>]) -> Result<Self, VkError> {
        let mut descriptor_set_layout = RawDescriptorSetLayout { bindings: bindings.to_vec(), ..Default::default() };

        let create_info = VkDescriptorSetLayoutCreateInfo::default().bindings(bindings);

        let result = vk_vulkan.v1_0().vk_create_descriptor_set_layout(&vk_device.vk_handle, &create_info, descriptor_set_layout.vk_handle.get_mut());

        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        Ok(descriptor_set_layout)
    }

    pub fn bindless(vk_vulkan: &VkVulkan, vk_device: &RawDevice, bindings: &[VkDescriptorSetLayoutBinding<'static>]) -> Result<Self, VkError> {
        let mut descriptor_set_layout = RawDescriptorSetLayout { bindings: bindings.to_vec(), ..Default::default() };

        let binding_flags = vec![VkDescriptorBindingFlags::VK_DESCRIPTOR_BINDING_PARTIALLY_BOUND_BIT | VkDescriptorBindingFlags::VK_DESCRIPTOR_BINDING_UPDATE_AFTER_BIND_BIT; bindings.len()];

        let mut layout_flags_create_info = VkDescriptorSetLayoutBindingFlagsCreateInfo::default().binding_flags(&binding_flags);

        let create_info = VkDescriptorSetLayoutCreateInfo::default().flags(VkDescriptorSetLayoutCreateFlags::VK_DESCRIPTOR_SET_LAYOUT_CREATE_UPDATE_AFTER_BIND_POOL_BIT).bindings(bindings).push_next(&mut layout_flags_create_info);

        let result = vk_vulkan.v1_0().vk_create_descriptor_set_layout(&vk_device.vk_handle, &create_info, descriptor_set_layout.vk_handle.get_mut());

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
    pub fn destroy(&self, vk_vulkan: &VkVulkan, vk_device: &RawDevice) {
        if self.vk_handle.get().is_null() {
            panic!("RawDescriptorSetLayout already destroyed or not initialized");
        }
        vk_vulkan.v1_0().vk_destroy_descriptor_set_layout(&vk_device.vk_handle, self.vk_handle.get());
        self.vk_handle.set(VkNonDispatchableHandle::null());
    }
}

impl RawDescriptorSetLayout {
    pub fn bindings(&self) -> &[VkDescriptorSetLayoutBinding<'static>] {
        &self.bindings
    }

    pub fn get_binding(&self, binding_number: u32) -> Option<&VkDescriptorSetLayoutBinding<'static>> {
        self.bindings.iter().find(|b| b.binding == binding_number)
    }
}
