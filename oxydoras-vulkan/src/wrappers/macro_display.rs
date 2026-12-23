/// Affiche un wrapper avec son nom et son handle, par exemple `RawBuffer[@...]`.
macro_rules! impl_display {
    ($module:ident::$type:ident) => {
        impl std::fmt::Display for crate::wrappers::$module::$type {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "{}[@{:?}]", stringify!($type), self.handle())
            }
        }
    };
}

impl_display!(allocation::RawAllocation);
impl_display!(allocator::RawAllocator);
impl_display!(buffer::RawBuffer);
impl_display!(command_buffer::RawCommandBuffer);
impl_display!(command_pool::RawCommandPool);
impl_display!(debugger::RawDebugger);
impl_display!(descriptor_pool::RawDescriptorPool);
impl_display!(descriptor_set::RawDescriptorSet);
impl_display!(descriptor_set_layout::RawDescriptorSetLayout);
impl_display!(device::RawDevice);
impl_display!(device_memory::RawDeviceMemory);
impl_display!(fence::RawFence);
impl_display!(image::RawImage);
impl_display!(image_view::RawImageView);
impl_display!(instance::RawInstance);
impl_display!(physical_device::RawPhysicalDevice);
impl_display!(pipeline::RawPipeline);
impl_display!(pipeline_layout::RawPipelineLayout);
impl_display!(queue::RawQueue);
impl_display!(sampler::RawSampler);
impl_display!(semaphore::RawSemaphore);
impl_display!(shader_module::RawShaderModule);
impl_display!(surface::RawSurface);
impl_display!(swap_chain::RawSwapChain);
impl_display!(swap_chain_image::RawSwapChainImage);
