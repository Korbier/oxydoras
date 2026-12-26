//! Symbolic identifiers for render graph resources (GPU images).
//!
//! Use named constants instead of raw numbers to refer to render targets.
//! This decouples pipeline code from allocation details and makes
//! dependencies between passes explicit and statically checkable.

use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::VkFormat;
use crate::engine::services::renderer_service::render_graph::pass::PassResource;

/// Opaque identifier for a render-graph managed image resource.
///
/// Always create instances as `pub const` — never construct them dynamically.
///
/// # Example
/// ```
/// use rendora::renderer::render_graph::resource_id::{ResourceId, RES_GEOMETRY_COLOR};
///
/// let id = RES_GEOMETRY_COLOR;
/// assert_eq!(id, ResourceId("geometry_color"));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ResourceId(pub &'static str);

/// Current swapchain image (imported each frame, not owned by the graph).
/// Layout transitions: `UNDEFINED/PRESENT_SRC` → `COLOR_ATTACHMENT` → `PRESENT_SRC`.
pub const RES_SWAPCHAIN: ResourceId = ResourceId("swapchain");
pub const RES_DEPTH: ResourceId = ResourceId("depth");

pub const PASS_RESOURCE_SWAPCHAIN: PassResource = PassResource {id: RES_SWAPCHAIN, format: VkFormat::VK_FORMAT_B8G8R8A8_SRGB, is_depth: false};
pub const PASS_RESOURCE_DEPTH: PassResource = PassResource {id: RES_DEPTH, format: VkFormat::VK_FORMAT_D32_SFLOAT, is_depth: true};
