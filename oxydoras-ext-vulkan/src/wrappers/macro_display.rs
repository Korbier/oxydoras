/// Affiche un wrapper avec son nom et son handle, par exemple `RawBuffer[@...]`.
macro_rules! impl_display {
    ($type:ident) => {
        impl std::fmt::Display for crate::wrappers::$type {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "{}[@{:?}]", stringify!($type), self.handle())
            }
        }
    };
}

impl_display!(RawAllocation);
impl_display!(RawAllocator);
impl_display!(RawBuffer);
impl_display!(RawCommandBuffer);
impl_display!(RawCommandPool);
impl_display!(RawDebugger);
impl_display!(RawDescriptorPool);
impl_display!(RawDescriptorSet);
impl_display!(RawDescriptorSetLayout);
impl_display!(RawDevice);
impl_display!(RawDeviceMemory);
impl_display!(RawFence);
impl_display!(RawImage);
impl_display!(RawImageView);
impl_display!(RawInstance);
impl_display!(RawPhysicalDevice);
impl_display!(RawPipeline);
impl_display!(RawPipelineLayout);
impl_display!(RawQueue);
impl_display!(RawSampler);
impl_display!(RawSemaphore);
impl_display!(RawShaderModule);
impl_display!(RawSurface);
impl_display!(RawSwapChain);
impl_display!(RawSwapChainImage);
