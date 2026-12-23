#[derive(Debug)]
pub struct Image {
    raw_device: Arc<RawDevice>,
    raw_image: RawImage,
    raw_device_memory: RawDeviceMemory,
}

impl Image {

    pub fn new(device: &Device, image_description: &RawImageDescription) -> Result<Self, VkError> {
        let raw_device = Arc::clone(device.raw());
        let raw_image = RawImage::new(&raw_device, image_description)?;
        let raw_device_memory = Image::allocate(device, &raw_image)?;

        Ok(Self { raw_device, raw_image, raw_device_memory })
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.raw_image.handle()
    }

    pub fn raw_image(&self) -> &RawImage {
        &self.raw_image
    }

    pub fn raw_device_memory(&self) -> &RawDeviceMemory {
        &self.raw_device_memory
    }

}

impl Image {
    fn allocate(&mut self, device: &Device, raw_image: &RawImage) -> Result<(), VkError> {

        let mut memory_properties = raw_image.memory_properties;
        if memory_properties.contains(VkMemoryPropertyFlags::VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT) {
            memory_properties |= VkMemoryPropertyFlags::VK_MEMORY_PROPERTY_HOST_COHERENT_BIT;
        }

        let requirements = &raw_buffer.memory_properties;

        let memory_type_index = device.raw_physical_device().find_memory_type(requirements.memory_type_bits, memory_properties)?;
        let raw_device_memory = RawDeviceMemory::new(device.raw(), &RawDeviceMemoryDescription { size: requirements.size, memory_type_index })?;

        raw_image.bind(&raw_device_memory)?;

        Ok(raw_device_memory)

    }
}
