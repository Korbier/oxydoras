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

impl_display!(crate::wrappers::buffer::Buffer);
impl_display!(crate::wrappers::command_buffer::CommandBuffer);
impl_display!(crate::wrappers::command_pool::CommandPool);
impl_display!(crate::wrappers::descriptor_pool::DescriptorPool);
impl_display!(crate::wrappers::descriptor_set::DescriptorSet);
impl_display!(crate::wrappers::descriptor_set_layout::DescriptorSetLayout);
impl_display!(crate::wrappers::device::Device);
impl_display!(crate::wrappers::fence::Fence);
impl_display!(crate::wrappers::image::Image);
impl_display!(crate::wrappers::image_view::ImageView);
impl_display!(crate::wrappers::instance::Instance);
impl_display!(crate::wrappers::physical_device::PhysicalDevice);
impl_display!(crate::wrappers::pipeline_layout::PipelineLayout);
impl_display!(crate::wrappers::sampler::Sampler);
impl_display!(crate::wrappers::semaphore::Semaphore);
impl_display!(crate::wrappers::shader_module::VkShaderModule);
impl_display!(crate::wrappers::surface::Surface);
impl_display!(crate::wrappers::swap_chain::SwapChain);

impl_display!(crate::wrappers::debugger::Debugger);
