#[macro_export]
macro_rules! impl_display {
    ($type:ty) => {
        impl std::fmt::Display for $type {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "{}[@{:?}]", stringify!($type), self.handle())
            }
        }
    };
}

impl_display!(crate::wrappers::buffer::RawBuffer);
impl_display!(crate::wrappers::command_buffer::RawCommandBuffer);
impl_display!(crate::wrappers::command_pool::RawCommandPool);
impl_display!(crate::wrappers::descriptor_pool::RawDescriptorPool);
impl_display!(crate::wrappers::descriptor_set::RawDescriptorSet);
impl_display!(crate::wrappers::descriptor_set_layout::RawDescriptorSetLayout);
impl_display!(crate::wrappers::device::RawDevice);
impl_display!(crate::wrappers::fence::RawFence);
impl_display!(crate::wrappers::image::RawImage);
impl_display!(crate::wrappers::image_view::RawImageView);
impl_display!(crate::wrappers::instance::RawInstance);
impl_display!(crate::wrappers::physical_device::RawPhysicalDevice);
impl_display!(crate::wrappers::pipeline_layout::RawPipelineLayout);
impl_display!(crate::wrappers::sampler::RawSampler);
impl_display!(crate::wrappers::semaphore::RawSemaphore);
impl_display!(crate::wrappers::shader_module::RawShaderModule);
impl_display!(crate::wrappers::surface::RawSurface);
impl_display!(crate::wrappers::swap_chain::RawSwapChain);
impl_display!(crate::wrappers::swap_chain_image::RawSwapChainImage);

impl_display!(crate::wrappers::debugger::RawDebugger);
