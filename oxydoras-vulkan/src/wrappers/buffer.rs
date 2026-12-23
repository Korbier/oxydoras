use std::sync::Arc;
use crate::binding::vk_vulkan_1_0::vk_types::VkSharingMode;
use crate::binding::vk_vulkan_1_0::vk_buffer_create_info::VkBufferCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::binding::vk_vulkan_1_0::vk_flags::{VkBufferUsageFlags, VkMemoryPropertyFlags};
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_types::{VkDeviceSize, VkMemoryRequirements};
use crate::errors::vk_error::VkError;
use crate::wrappers::device::RawDevice;
use crate::wrappers::device_memory::RawDeviceMemory;

#[derive(Debug, Clone, Copy)]
pub struct RawBufferDescription {
    pub size: u64,
    pub usage: VkBufferUsageFlags,
    pub memory_properties: VkMemoryPropertyFlags,
    pub sharing_mode: VkSharingMode,
}

impl RawBufferDescription {
    pub fn new(size: u64, usage: VkBufferUsageFlags, memory_properties: VkMemoryPropertyFlags) -> Self {
        Self { size, usage, memory_properties, sharing_mode: VkSharingMode::VK_SHARING_MODE_EXCLUSIVE }
    }
}

#[derive(Debug)]
pub struct RawBuffer {
    pub(crate) vk_handle: VkNonDispatchableHandle,
    device: Arc<RawDevice>,

    //Other informations
    pub(crate) requested_size: VkDeviceSize,
    pub(crate) size: VkDeviceSize,
    pub(crate) usage: VkBufferUsageFlags,

    memory: Option<Arc<RawDeviceMemory>>,
    pub(crate) memory_requirements: VkMemoryRequirements,
    pub(crate) memory_properties: VkMemoryPropertyFlags,
}

/// Wrapper pattern
///
/// new(...)
///     Creates the Vulkan object.
///
/// handle()
///     Returns the underlying Vulkan handle.
impl RawBuffer {
    pub fn new(device: &Arc<RawDevice>, buffer_description: &RawBufferDescription) -> Result<Self, VkError> {
        let create_infos = VkBufferCreateInfo::default().size(buffer_description.size).usage(buffer_description.usage).sharing_mode(buffer_description.sharing_mode);

        let mut vk_handle = VkNonDispatchableHandle::default();
        let result = device.vulkan().v1_0().vk_create_buffer(&device.vk_handle, &create_infos, &mut vk_handle);
        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        let memory_requirements = RawBuffer::get_memory_requirements(device, vk_handle);

        Ok(Self {
            vk_handle,
            device: Arc::clone(device),
            requested_size: buffer_description.size,
            size: memory_requirements.size,
            usage: buffer_description.usage,
            memory: None,
            memory_requirements,
            memory_properties: buffer_description.memory_properties,
        })
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle
    }
}

impl Drop for RawBuffer {
    fn drop(&mut self) {
        self.device.vulkan().v1_0().vk_destroy_buffer(&self.device.vk_handle, self.vk_handle);
    }
}

impl RawBuffer {
    pub fn size(&self) -> VkDeviceSize {
        self.size
    }

    pub fn requested_size(&self) -> VkDeviceSize {
        self.requested_size
    }

    pub fn usage(&self) -> VkBufferUsageFlags {
        self.usage
    }

    pub fn memory_requirements(&self) -> &VkMemoryRequirements {
        &self.memory_requirements
    }

    /// Associe le buffer au début de `memory`, et la garde en vie autant que le buffer. Vulkan n'autorise qu'un seul appel.
    pub fn bind(&mut self, memory: &Arc<RawDeviceMemory>) -> Result<(), VkError> {
        if self.memory.is_some() {
            return Err(VkError::BufferAlreadyBound);
        }

        self.device.vulkan().v1_0().vk_bind_buffer_memory(&self.device.vk_handle, self.vk_handle, memory.handle(), 0).into_result()?;
        self.memory = Some(Arc::clone(memory));
        Ok(())
    }
}

//Private
impl RawBuffer {
    fn get_memory_requirements(device: &RawDevice, vk_handle: VkNonDispatchableHandle) -> VkMemoryRequirements {
        let mut memory_requirements = VkMemoryRequirements::default();
        device.vulkan().v1_0().vk_get_buffer_memory_requirements(&device.vk_handle, vk_handle, &mut memory_requirements);
        memory_requirements
    }
}
