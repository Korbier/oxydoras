//! Central registry for render-graph managed GPU images.
//!
//! The `ResourceRegistry` owns all *transient* render targets (geometry color,
//! depth buffer, future SSAO buffer…).  One `VkImage` + `VkImageView` pair is
//! allocated **per frame in flight** for each declared resource.
//!
//! Swapchain images are *not* stored here — they are owned by `VkSwapChain` and
//! imported into the registry each frame via `import_swapchain`.

use std::collections::HashMap;
use std::sync::Arc;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkFormat, VkImageTiling};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_flags::{VkImageUsageFlags, VkMemoryPropertyFlags};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::VkExtent3D;
use oxydoras_vulkan::engine::image::gpu_image::GpuImage;
use oxydoras_vulkan::engine::vulkan_context::VulkanContext;
use oxydoras_vulkan::engine::image::image_resource_trait::ImageResourceTrait;
use oxydoras_vulkan::engine::image::image_view_resource_trait::ImageViewResourceTrait;
use oxydoras_vulkan::engine::swapchain::managed_swap_chain::ManagedSwapChain;
use oxydoras_vulkan::wrappers::image::{Image, ImageDescription};
use oxydoras_vulkan::wrappers::image_view::ImageView;
use crate::engine::services::renderer_service::render_graph::pass::PassResource;
use crate::engine::services::renderer_service::render_graph::resource_id::ResourceId;

// ── Transient resource description ──────────────────────────────────────────

/// Full description of a transient (render-graph owned) image resource.
/// Stored alongside the live allocations so the registry can recreate them
/// after a swapchain resize without re-specifying all parameters.
#[derive(Clone, Debug)]
pub struct TransientDescription {
    pub format: VkFormat,
    pub tiling: VkImageTiling,
    pub usage: VkImageUsageFlags,
    pub memory_properties: VkMemoryPropertyFlags,
    /// When `true` the image is (re-)created with the current swapchain extent.
    /// When `false` a fixed `extent` stored in the desc is used (e.g. shadow maps).
    pub match_swapchain_extent: bool,
    /// Used only when `match_swapchain_extent == false`.
    pub fixed_extent: VkExtent3D,
}

impl TransientDescription {

    /// Convenience: a transient that always matches the swapchain size.
    pub fn swapchain_sized(format: VkFormat, tiling: VkImageTiling, usage: VkImageUsageFlags, memory_properties: VkMemoryPropertyFlags) -> Self {
        TransientDescription {
            format,
            tiling,
            usage,
            memory_properties,
            match_swapchain_extent: true,
            fixed_extent: VkExtent3D::default(),
        }
    }

    pub fn from_pass_resource(pass_resource: PassResource) -> Self {
        TransientDescription::swapchain_sized(
            pass_resource.format,
            VkImageTiling::VK_IMAGE_TILING_OPTIMAL,
            if pass_resource.is_depth {
                VkImageUsageFlags::VK_IMAGE_USAGE_DEPTH_STENCIL_ATTACHMENT_BIT
            } else {
                VkImageUsageFlags::VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT | VkImageUsageFlags::VK_IMAGE_USAGE_SAMPLED_BIT
            },
            VkMemoryPropertyFlags::VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT,
        )
    }

    fn resolve_extent(&self, swap_chain: &ManagedSwapChain) -> VkExtent3D {
        if self.match_swapchain_extent {
            VkExtent3D::from(swap_chain.extent2d().clone())
        } else {
            self.fixed_extent
        }
    }

}


// ── Internal entry ───────────────────────────────────────────────────────────

#[derive(Debug)]
struct ResourceEntry {
    desc: TransientDescription,
    /// One (image, view) pair per frame in flight.
    frames: Vec<GpuImage>,
}

impl ResourceEntry {
    fn allocate(vk_context: Arc<VulkanContext>, desc: &TransientDescription, frames_count: usize) -> Vec<GpuImage> {
        let extent = desc.resolve_extent(&vk_context.swap_chain());
        (0..frames_count).map(|_| {

            let mut image = Image::new(vk_context.vulkan(), vk_context.device(), &ImageDescription {
                format: desc.format,
                extent,
                tiling: desc.tiling,
                usage: desc.usage,
                memory_properties: desc.memory_properties,
                ..Default::default()
            }).expect("ResourceRegistry: failed to allocate transient image");
            image.allocate(vk_context.vulkan(), vk_context.physical_device(), vk_context.device()).expect("ResourceRegistry: failed to allocate transient image");

            let image_view = ImageView::from_image(vk_context.vulkan(), vk_context.device(), &image).expect("ResourceRegistry: failed to create transient image view");

            GpuImage::new(image, image_view)

        }).collect()
    }

    fn destroy_frames(vk_context: Arc<VulkanContext>, frames: &[GpuImage]) {
        for entry in frames {
            entry.image_view().destroy(vk_context.vulkan(), vk_context.device());
            entry.image().destroy(vk_context.vulkan(), vk_context.device());
        }
    }

}

// ── Public API ───────────────────────────────────────────────────────────────

/// Central registry for render-graph managed GPU images.
#[derive(Debug)]
pub struct RenderGraphRegistry {
    entries: HashMap<&'static str, ResourceEntry>,
    frames_count: usize,
}

impl RenderGraphRegistry {

    /// Creates an empty registry.  Call `declare_transient` to register resources.
    pub fn new(frames_count: usize) -> Self {
        RenderGraphRegistry {
            entries: HashMap::new(),
            frames_count,
        }
    }

    /// Declares and immediately allocates a transient resource.
    ///
    /// Panics if a resource with the same `id` has already been declared.
    pub fn declare_transient_from_id(&mut self, vk_context: Arc<VulkanContext>, id: ResourceId, desc: TransientDescription) {
        assert!(
            !self.entries.contains_key(id.0),
            "ResourceRegistry: '{}' declared twice", id.0
        );
        let frames = ResourceEntry::allocate(vk_context, &desc, self.frames_count);
        self.entries.insert(id.0, ResourceEntry { desc, frames });
    }


    /// Declares and immediately allocates a transient resource.
    ///
    /// Panics if a resource with the same `id` has already been declared.
    pub fn declare_transient(&mut self, vk_context: Arc<VulkanContext>, resource: PassResource, desc: TransientDescription) {
        assert!(
            !self.entries.contains_key(resource.id.0),
            "ResourceRegistry: '{}' declared twice", resource.id.0
        );
        let frames = ResourceEntry::allocate(vk_context, &desc, self.frames_count);
        self.entries.insert(resource.id.0, ResourceEntry { desc, frames });
    }

    /// Returns the image and view for a given resource and frame index.
    ///
    /// Panics if `id` was not declared, or `frame >= frames_count`.
    pub fn get_from_id(&self, id: ResourceId, frame: usize) -> &GpuImage {
        let entry = self.entries.get(id.0)
            .unwrap_or_else(|| panic!("ResourceRegistry: '{}' not declared", id.0));
        &entry.frames[frame]
    }

    /// Returns the image and view for a given resource and frame index.
    ///
    /// Panics if `id` was not declared, or `frame >= frames_count`.
    pub fn get(&self, resource: PassResource, frame: usize) -> &GpuImage {
        let entry = self.entries.get(resource.id.0)
            .unwrap_or_else(|| panic!("ResourceRegistry: '{}' not declared", resource.id.0));
        &entry.frames[frame]
    }

    /// Returns the `VkFormat` a transient resource was declared with.
    ///
    /// Panics if `id` was not declared.
    pub fn format(&self, id: ResourceId) -> VkFormat {
        self.entries.get(id.0)
            .unwrap_or_else(|| panic!("ResourceRegistry: '{}' not declared", id.0))
            .desc.format
    }

    /// Destroys all GPU resources owned by the registry.
    ///
    /// After this call the registry is empty.  Call `declare_transient` again
    /// (or `recreate_all`) before using any resource.
    pub fn destroy_all(&mut self, vk_context: Arc<VulkanContext>) {
        for (_, entry) in &self.entries {
            ResourceEntry::destroy_frames(vk_context.clone(), &entry.frames);
        }
        self.entries.clear();
    }

    /// Destroys and reallocates all previously declared transients.
    ///
    /// Intended for swapchain resize: call after `VkSwapChain` has been
    /// recreated so that `match_swapchain_extent` resources get the new size.
    pub fn recreate_all(&mut self, vk_context: Arc<VulkanContext>) {
        for entry in self.entries.values_mut() {
            ResourceEntry::destroy_frames(vk_context.clone(), &entry.frames);
            entry.frames = ResourceEntry::allocate(vk_context.clone(), &entry.desc, self.frames_count);
        }
    }

    /// Number of frames in flight the registry was created for.
    pub fn frames_count(&self) -> usize {
        self.frames_count
    }

}
