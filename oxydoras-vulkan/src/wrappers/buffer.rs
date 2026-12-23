use std::cell::Cell;
use std::ffi::c_void;
use std::slice;
use tracing::trace;
use crate::binding::vk_vulkan_1_0::vk_types::VkSharingMode;
use crate::binding::vk_vulkan::VkVulkan;
use crate::binding::vk_vulkan_1_0::vk_buffer_create_info::VkBufferCreateInfo;
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::binding::vk_vulkan_1_0::vk_flags::{VkBufferUsageFlags, VkMemoryMapFlags, VkMemoryPropertyFlags};
use crate::binding::vk_vulkan_1_0::vk_memory_allocation_info::VkMemoryAllocateInfo;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_types::{VkDeviceSize, VkMemoryRequirements};
use crate::errors::vk_error::VkError;
use crate::wrappers::device::RawDevice;
use crate::wrappers::device_memory::RawDeviceMemory;
use crate::wrappers::physical_device::RawPhysicalDevice;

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

#[derive(Debug, Default)]
pub struct RawBuffer {

    pub(crate) vk_handle: VkNonDispatchableHandle,
    device: Arc<RawDevice>,

    pub(crate) requested_size: VkDeviceSize,
    pub(crate) size: VkDeviceSize,

    pub(crate) usage: VkBufferUsageFlags,
    pub(crate) memory_requirements: VkMemoryRequirements,
    pub(crate) memory_properties: VkMemoryPropertyFlags,

    pub data: *mut c_void,
    mapped: bool,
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
impl RawBuffer {
    pub fn new(vk_device: &Arc<RawInstance>, buffer_description: &RawBufferDescription) -> Result<Self, VkError> {
       
       
        let create_infos = VkBufferCreateInfo::default().size(buffer_description.size).usage(buffer_description.usage).sharing_mode(buffer_description.sharing_mode);

        let mut vk_handle = VkNonDispatchableHandle::default();
        let result = vk_vulkan.v1_0().vk_create_buffer(&vk_device.vk_handle, &create_infos, vk_handle.get_mut());

        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }

        let buffer = {
            vk_handle,
            device: Arc::clone(vk_device),
            usage: buffer_description.usage,
            memory_requirements: RawBuffer::get_memory_requirements(vk_vulkan, vk_device, &buffer),
            requested_size: buffer_description.size,
            size: buffer.memory_requirements.size,
            memory_properties: buffer_description.memory_properties,
        };

        Ok(buffer)

    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle.get()
    }

    /// Releases the buffer and its memory if they were allocated.
    pub fn destroy(&self, vk_device: &RawDevice) {
        if self.vk_handle.get().is_null() {
            return;
        }

        if self.mapped {
            self.device.vulkan().v1_0().vk_unmap_memory(&self.device.vk_handle, self.vk_device_memory_handle.get());
        }

        self.device.vulkan().v1_0().vk_destroy_buffer(&self.device.vk_handle, self.vk_handle.get());
        if !self.vk_device_memory_handle.get().is_null() {
            self.device.vulkan().v1_0().vk_free_memory(&self.device.vk_handle, self.vk_device_memory_handle.get());
        }

        self.vk_handle.set(VkNonDispatchableHandle::null());
        self.vk_device_memory_handle.set(VkNonDispatchableHandle::null());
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

    pub fn allocate(&mut self, vk_vulkan: &VkVulkan, vk_physical_device: &RawPhysicalDevice, vk_device: &RawDevice) -> Result<(), VkError> {
        let memory_type_index = vk_physical_device.find_memory_type(self.memory_requirements.memory_type_bits, self.memory_properties)?;

        let allocate_infos = VkMemoryAllocateInfo::default().allocation_size(self.size).memory_type_index(memory_type_index);

        let result = vk_vulkan.v1_0().vk_allocate_memory(&vk_device.vk_handle, &allocate_infos, self.vk_device_memory_handle.get_mut());
        if result != VkResult::VK_SUCCESS {
            self.vk_device_memory_handle.set(VkNonDispatchableHandle::null());
            return Err(result.into());
        }

        let result = vk_vulkan.v1_0().vk_bind_buffer_memory(&vk_device.vk_handle, self.vk_handle.get(), self.vk_device_memory_handle.get(), 0);
        if result != VkResult::VK_SUCCESS {
            vk_vulkan.v1_0().vk_free_memory(&vk_device.vk_handle, self.vk_device_memory_handle.get());
            self.vk_device_memory_handle.set(VkNonDispatchableHandle::null());
            return Err(result.into());
        }

        if self.memory_properties.contains(VkMemoryPropertyFlags::VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT) {
            let result = vk_vulkan.v1_0().vk_map_memory(&vk_device.vk_handle, self.vk_device_memory_handle.get(), 0, self.size, VkMemoryMapFlags::default(), &mut self.data);
            if result != VkResult::VK_SUCCESS {
                vk_vulkan.v1_0().vk_free_memory(&vk_device.vk_handle, self.vk_device_memory_handle.get());
                self.vk_device_memory_handle.set(VkNonDispatchableHandle::null());
                return Err(result.into());
            }
            self.mapped = true;
        }

        trace!("{} size={} usage={:?}", self.handle(), self.size, self.usage);

        Ok(())
    }

    /// Associe le buffer au début de `memory`, qui doit rester en vie autant que lui.
    pub fn bind(&self, device: &RawDevice, memory: &RawDeviceMemory) -> Result<(), VkError> {
        device.vulkan().v1_0().vk_bind_buffer_memory(&device.vk_handle, self.vk_handle.get(), memory.handle(), 0).into_result()
    }

    pub fn map(&mut self, vk_vulkan: &VkVulkan, vk_device: &RawDevice) -> Result<(), VkError> {
        if self.mapped {
            return Ok(());
        }

        let result = vk_vulkan.v1_0().vk_map_memory(&vk_device.vk_handle, self.vk_device_memory_handle.get(), 0, self.size, VkMemoryMapFlags::default(), &mut self.data);
        if result != VkResult::VK_SUCCESS {
            return Err(result.into());
        }
        self.mapped = true;
        Ok(())
    }

    pub fn write<T: Copy>(&mut self, slice: &[T]) -> Result<(), VkError> {
        self.write_at(0, slice)
    }

    pub fn write_at<T: Copy>(&mut self, offset: u32, data: &[T]) -> Result<(), VkError> {
        if !self.mapped {
            return Err(VkError::BufferNotMapped);
        }

        let write_size = std::mem::size_of_val(data);
        if offset as usize + write_size > self.size as usize {
            return Err(VkError::BufferWriteOutOfBounds { offset: offset as usize, write_size, buffer_size: self.size as usize });
        }

        // SAFETY: self.data is a valid host-visible mapped pointer (self.mapped == true),
        // and the bounds check above guarantees offset + write_size <= self.size.
        unsafe {
            let ptr = self.data.cast::<u8>().add(offset as _).cast::<T>();
            let dst = slice::from_raw_parts_mut(ptr, data.len());
            dst.copy_from_slice(data);
        }

        Ok(())
    }
}

//Private
impl RawBuffer {
    fn get_memory_requirements(vk_vulkan: &VkVulkan, vk_device: &RawDevice, buffer: &RawBuffer) -> VkMemoryRequirements {
        let mut memory_requirements = VkMemoryRequirements::default();
        vk_vulkan.v1_0().vk_get_buffer_memory_requirements(&vk_device.vk_handle, buffer.vk_handle.get(), &mut memory_requirements);
        memory_requirements
    }
}
