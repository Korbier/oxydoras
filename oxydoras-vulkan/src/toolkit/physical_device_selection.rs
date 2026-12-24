use crate::engine::device_selection::queue_indices::QueueIndices;
use crate::wrappers::physical_device::PhysicalDevice;

#[derive(Debug)]
pub struct PhysicalDeviceSelection {
    pub physical_device: PhysicalDevice,
    pub queue_indices: QueueIndices,
}