
#[derive(Clone, Copy, Debug)]
pub struct ManagedSwapChainDescription {
    pub width: u32,
    pub height: u32,
    pub vsync: bool,
    pub frame_count: u32,
    pub queue_indices: QueueIndices
}

#[derive(Debug)]
pub struct ManagedSwapChain {

    swap_chain: SwapChain,
    details: SwapChainSupportDetails,
    images: Vec<SwapChainImage>,

    extent2d: VkExtent2D,

}

impl ManagedSwapChain {

    pub fn new(vk_vulkan: &VkVulkan, instance: &Instance, physical_device_selection: &PhysicalDeviceSelection, device: &Device, vk_surface: &Surface, description: &ManagedSwapChainDescription) -> Result<ManagedSwapChain, VkError> {

        let details = SwapChainSupportDetails::new(vk_vulkan, instance, &physical_device_selection.physical_device, vk_surface)?;

        let swap_chain_description = crate::wrappers::swap_chain::SwapChainDescription {
            surface_format: SwapChainSelector::select_surface_format(&details)?,
            present_mode: SwapChainSelector::select_present_mode(&details, description.vsync)?,
            image_extent: SwapChainSelector::select_extent(&details, description.width, description.height),
            image_count:  SwapChainSelector::select_image_count(&details, description.frame_count),
            queue_present_family: description.queue_indices.present_family,
            queue_graphic_family: description.queue_indices.graphics_family,
        };

        let swap_chain = SwapChain::new(vk_vulkan, instance, device, vk_surface, &swap_chain_description)?;

        let handles = match swap_chain.fetch_images(vk_vulkan, instance, device) {
            Ok(handles) => handles,
            Err(err) => {
                swap_chain.destroy(vk_vulkan, instance, device);
                return Err(err);
            }
        };

        let mut swap_chain_images = Vec::new();

        for handle in handles.iter() {
            match SwapChainImage::new(vk_vulkan, device, &swap_chain, *handle) {
                Ok(swap_chain_image) => swap_chain_images.push(swap_chain_image),
                Err(err) => {
                    // Roll back everything already created on this error path: the images
                    // created so far in this loop, then the swap chain itself.
                    swap_chain_images.iter().for_each(|image: &SwapChainImage| image.destroy(vk_vulkan, device));
                    swap_chain.destroy(vk_vulkan, instance, device);
                    return Err(err);
                }
            }
        }

        Ok(ManagedSwapChain {
            swap_chain,
            details,
            images: swap_chain_images,
            extent2d: swap_chain_description.image_extent,
        })

    }

    pub fn destroy(&self, vk_vulkan: &VkVulkan, vk_instance: &Instance, vk_device: &Device) {
        self.images.iter().for_each(|image| image.destroy(vk_vulkan, vk_device));
        self.swap_chain().destroy(vk_vulkan, vk_instance, vk_device)
    }

    pub fn swap_chain(&self) -> &SwapChain {
        &self.swap_chain
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.swap_chain.handle()
    }

    pub fn details(&self) -> &SwapChainSupportDetails {
        &self.details
    }

    pub fn image(&self, image_index: usize) -> &SwapChainImage {
        &self.images[image_index]
    }

    pub fn images(&self) -> &Vec<SwapChainImage> {
        &self.images
    }

    pub fn extent2d(&self) -> &VkExtent2D {
        &self.extent2d
    }

    pub fn swap_chain_image_count(&self) -> u32 {
        self.swap_chain().image_count
    }

    pub fn format(&self) -> VkFormat {
        self.swap_chain().surface_format.format
    }

}