use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::errors::vk_error::VkError;
use crate::toolkit::context::device::Device;
use crate::wrappers::RawSampler;

pub use crate::wrappers::RawSamplerDescription as SamplerDescription;

/// La façon dont un shader lit une texture : filtrage, répétition, mipmaps. Un seul peut servir à beaucoup d'images.
#[derive(Debug)]
pub struct Sampler {
    raw_sampler: RawSampler,
}

impl Sampler {
    pub fn new(device: &Device, description: &SamplerDescription) -> Result<Self, VkError> {
        Ok(Self { raw_sampler: RawSampler::new(device.raw(), description)? })
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.raw_sampler.handle()
    }

    pub fn raw_sampler(&self) -> &RawSampler {
        &self.raw_sampler
    }
}
