//! Render graph compilation: topological sort, barrier computation, and execution.
//!
//! # Overview
//!
//! The render graph replaces the hard-coded pipeline execution chain with a
//! declarative, automatically-ordered system:
//!
//! ```text
//! RenderGraphBuilder                      CompiledRenderGraph
//! ──────────────────                      ───────────────────
//! add_pass(geometry.as_pass())  ─compile─►  [geometry]  pre: [COLOR→ATTACHMENT, DEPTH→DEPTH]
//! add_pass(ui.as_pass())                    [ui]         pre: [COLOR→SHADER_READ, SC→ATTACHMENT]
//!                                                        post:[SC→PRESENT_SRC]
//! ```
//!
//! At runtime, [`CompiledRenderGraph::execute`] iterates compiled passes in order,
//! injecting the pre-computed barriers before (and after) each pass.
//!
//! # Lifecycle
//!
//! 1. Build: call `add_pass()` for each pipeline (once per frame or once at startup).
//! 2. Compile: `builder.compile()` → `CompiledRenderGraph` (O(n²) but done once).
//! 3. Execute: `graph.execute(cmd, registry, base, frame, image_index)` (hot path).
//!
//! Recompile when the set of passes changes (scene switch).
//! Swapchain resize does **not** require recompilation.

use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::VkImageLayout;
use oxydoras_vulkan::engine::command::managed_command_buffer::ManagedCommandBuffer;
use oxydoras_vulkan::engine::vulkan_context::VulkanContext;
use crate::common::error::CoreError;
use crate::engine::services::renderer_service::render_graph::pass::{AttachmentAccess, PassContext, Pass};
use crate::engine::services::renderer_service::render_graph::resource_id::{ResourceId, RES_SWAPCHAIN};
use crate::engine::services::renderer_service::render_graph::render_graph_registry::RenderGraphRegistry;
// ── BarrierTarget ─────────────────────────────────────────────────────────────

/// The GPU image a computed barrier applies to.
///
/// Transient images are owned by the [`RenderGraphRegistry`] and indexed by
/// `(ResourceId, frame)`.  The swapchain image changes each frame (rotated by
/// the presentation engine) and is resolved from `image_index` at runtime.
#[derive(Debug, Clone, Copy)]
pub enum BarrierTarget {
    /// A render-graph managed transient resource (geometry color, depth, SSAO…).
    Transient(ResourceId),
    /// The current swapchain image — the exact `VkImage` is resolved from
    /// `renderer_base.vk_swap_chain.images()[image_index]` at execution time.
    Swapchain,
}

// ── ComputedBarrier ───────────────────────────────────────────────────────────

/// A Vulkan image layout transition computed at graph-compile time.
///
/// Only `new_layout` is stored here: the old layout is read from
/// [`VkImage::current_layout`] at runtime via
/// [`VkCommandWrapper::transition_image_layout`], which updates the tracked
/// layout automatically after the barrier.
#[derive(Debug, Clone, Copy)]
pub struct ComputedBarrier {
    /// Which image to transition.
    pub target: BarrierTarget,
    /// The layout the image must be in when the pass (or presentation) starts.
    pub new_layout: VkImageLayout,
}

// ── CompiledPass ──────────────────────────────────────────────────────────────

/// A render pass with its automatically computed barriers.
///
/// `pre_barriers` are injected immediately before `pass.execute` is called.
/// `post_barriers` are injected immediately after (needed for `Present` writes
/// that must finish in `PRESENT_SRC_KHR` layout).
pub struct CompiledPass {
    /// The render pass declaration (name, reads, writes, execute closure).
    pub pass: Box<dyn Pass>,
    /// Layout transitions to perform BEFORE this pass executes.
    pub pre_barriers: Vec<ComputedBarrier>,
    /// Layout transitions to perform AFTER this pass executes.
    pub post_barriers: Vec<ComputedBarrier>,
}

// ── CompiledRenderGraph ───────────────────────────────────────────────────────

/// Sorted and barrier-annotated render graph, ready for per-frame execution.
///
/// Created by [`RenderGraphBuilder::compile`].
/// Rebuild when the set of passes changes (scene switch); swapchain resize does
/// **not** require recompilation.
pub struct CompiledRenderGraph {
    passes: Vec<CompiledPass>,
}

impl CompiledRenderGraph {

    /// Executes all passes in topological order with automatic barrier injection.
    ///
    /// # Parameters
    /// - `cmd`: Vulkan command wrapper (passed by value, returned by value — fluent chain).
    /// - `registry`: transient image registry for resource lookup.
    /// - `renderer_base`: Vulkan infrastructure (swapchain, device, extent…).
    /// - `frame`: current frame-in-flight index (for per-frame resource selection).
    /// - `image_index`: swapchain image index acquired this frame.
    pub fn execute<'a>(
        &mut self,
        render_graph_registry: &RenderGraphRegistry,
        pass_context: &mut PassContext<'a>,
    ) -> Result<(), CoreError> {

        for compiled_pass in &mut self.passes {
            for barrier in &compiled_pass.pre_barriers {
                apply_barrier(
                    &pass_context.vk_context,
                    pass_context.command_buffer,
                    barrier, render_graph_registry,
                    pass_context.frame_index,
                    pass_context.image_index
                );
            }
            compiled_pass.pass.execute(pass_context)?;
            for barrier in &compiled_pass.post_barriers {
                apply_barrier(
                    &pass_context.vk_context,
                    pass_context.command_buffer,
                    barrier, render_graph_registry,
                    pass_context.frame_index,
                    pass_context.image_index
                );
            }
        }

        Ok(())

    }

    pub fn destroy_all(&mut self, vk_context: Arc<VulkanContext>) {
        for compiled_pass in &mut self.passes {
            compiled_pass.pass.destroy(vk_context.clone());
        }
    }

    pub fn resize_all(
        &mut self,
        vk_context: Arc<VulkanContext>,
        render_graph_registry: &RenderGraphRegistry,
        new_extent: &oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::VkExtent2D,
    ) -> Result<(), CoreError> {
        for compiled_pass in &mut self.passes {
            compiled_pass.pass.resize(vk_context.clone(), render_graph_registry, new_extent)?;
        }
        Ok(())
    }

}

// ── RenderGraphBuilder ────────────────────────────────────────────────────────

/// Collects pass declarations and compiles them into a [`CompiledRenderGraph`].
///
/// # Example
///
/// ```ignore
/// let mut builder = RenderGraphBuilder::new();
/// builder.add_pass(geometry_pipeline.as_pass(&data));
/// builder.add_pass(ui_pipeline.as_pass(&data));
/// let graph = builder.compile();
/// // graph.execute(cmd, &registry, &renderer_base, frame, image_index);
/// ```
pub struct RenderGraphBuilder {
    passes: Vec<Box<dyn Pass>>,
}

impl RenderGraphBuilder {

    /// Creates an empty builder.
    pub fn new() -> Self {
        RenderGraphBuilder { passes: Vec::new() }
    }

    /// Appends a pass to the graph.
    ///
    /// Order of `add_pass` calls does **not** need to match execution order —
    /// [`compile`](Self::compile) determines the correct order via topological sort.
    pub fn add_pass(&mut self, pass: Box<dyn Pass>) -> &mut Self {
        self.passes.push(pass);
        self
    }

    /// Compiles the graph into sorted, barrier-annotated passes.
    ///
    /// Steps:
    /// 1. Topological sort (Kahn's algorithm) — writers before readers.
    /// 2. Barrier computation — one transition per layout change per resource.
    ///
    /// # Panics
    /// Panics if the pass dependency graph contains a cycle (e.g., A reads X
    /// and B writes X, but A also writes Y and B reads Y).
    pub fn compile(self) -> CompiledRenderGraph {
        let sorted = topological_sort(self.passes);
        let passes = compute_barriers(sorted);
        CompiledRenderGraph { passes }
    }

}

impl Default for RenderGraphBuilder {
    fn default() -> Self {
        Self::new()
    }
}

// ── Topological sort (Kahn's algorithm) ───────────────────────────────────────

/// Sorts passes so that each writer comes before all its readers.
///
///
/// For every pair (i, j): if pass i reads a resource that pass j writes,
/// pass i depends on pass j, so j must come before i.
///
/// Uses BFS (Kahn's algorithm):
/// - Build in-degree table and adjacency list.
/// - Start from all passes with in-degree 0 (no dependencies).
/// - Peel one pass at a time, decrement dependents' in-degrees.
///
/// Time complexity: O(P² + E) where P = number of passes, E = dependency edges.
/// For typical render graphs (< 20 passes) this is negligible.
fn topological_sort(passes: Vec<Box<dyn Pass>>) -> Vec<Box<dyn Pass>> {
    let n = passes.len();

    // dependents[j] = passes that must come AFTER pass j
    let mut dependents: Vec<Vec<usize>> = vec![vec![]; n];
    // in_degree[i] = number of passes that must come BEFORE pass i
    let mut in_degree = vec![0usize; n];

    for i in 0..n {
        for j in 0..n {
            if i == j { continue; }
            // Does pass i read something that pass j writes?
            let i_depends_on_j = passes[i].reads().iter().any(|read| {
                passes[j].writes().iter().any(|write| write.resource == read.resource)
            });
            if i_depends_on_j {
                in_degree[i] += 1;
                dependents[j].push(i);
            }
        }
    }

    // BFS from all "root" passes (no dependencies).
    let mut queue: VecDeque<usize> = (0..n)
        .filter(|&i| in_degree[i] == 0)
        .collect();

    let mut sorted_indices = Vec::with_capacity(n);
    while let Some(idx) = queue.pop_front() {
        sorted_indices.push(idx);
        for &dependent in &dependents[idx] {
            in_degree[dependent] -= 1;
            if in_degree[dependent] == 0 {
                queue.push_back(dependent);
            }
        }
    }

    assert_eq!(
        sorted_indices.len(), n,
        "Render graph cycle detected! Check pass read/write declarations for circular dependencies."
    );

    // Move passes into result order using Option slots (avoids index-based clone).
    let mut slots: Vec<Option<Box<dyn Pass>>> = passes.into_iter().map(Some).collect();
    sorted_indices.into_iter().map(|i| slots[i].take().unwrap()).collect()
}

// ── Barrier computation ───────────────────────────────────────────────────────

/// Image layout required by a pass *before* it starts executing.
///
/// - `ColorWrite` / `Present` → the pass renders into the image as a color
///   attachment → `COLOR_ATTACHMENT_OPTIMAL`.
/// - `DepthWrite` → depth/stencil rendering → `DEPTH_STENCIL_ATTACHMENT_OPTIMAL`.
/// - `ShaderRead` → sampled in a fragment shader → `SHADER_READ_ONLY_OPTIMAL`.
fn pre_pass_layout(access: AttachmentAccess) -> VkImageLayout {
    match access {
        AttachmentAccess::ColorWrite => VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL,
        AttachmentAccess::DepthWrite => VkImageLayout::VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL,
        AttachmentAccess::DepthRead  => VkImageLayout::VK_IMAGE_LAYOUT_DEPTH_STENCIL_READ_ONLY_OPTIMAL,
        AttachmentAccess::ShaderRead => VkImageLayout::VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL,
        // Present writes first render into the image as a color attachment…
        AttachmentAccess::Present    => VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL,
    }
}

/// Image layout required *after* a pass finishes, if it differs from `pre_pass_layout`.
///
/// Currently only `Present` writes need a post-barrier:
/// the image must be in `PRESENT_SRC_KHR` layout for the GPU to display it.
fn post_pass_layout(access: AttachmentAccess) -> Option<VkImageLayout> {
    match access {
        // …then the swapchain image must transition to PRESENT_SRC_KHR.
        AttachmentAccess::Present => Some(VkImageLayout::VK_IMAGE_LAYOUT_PRESENT_SRC_KHR),
        _ => None,
    }
}

/// Maps a `ResourceId` to the correct [`BarrierTarget`] variant.
fn to_barrier_target(id: ResourceId) -> BarrierTarget {
    if id == RES_SWAPCHAIN {
        BarrierTarget::Swapchain
    } else {
        BarrierTarget::Transient(id)
    }
}

/// Annotates each sorted pass with the barriers it needs.
///
/// Processes passes in topological order, tracking the current layout of every
/// resource.  For each pass attachment:
/// - If the resource is not already in the required layout → emit a pre-barrier.
/// - After the pass, check for post-barriers (e.g., `PRESENT_SRC_KHR`).
///
/// Initial layout of all resources: `VK_IMAGE_LAYOUT_UNDEFINED`
/// (images start undefined after allocation; subsequent frames inherit the
/// final layout tracked on each [`VkImage::current_layout`]).
fn compute_barriers(sorted_passes: Vec<Box<dyn Pass>>) -> Vec<CompiledPass> {
    // Maps resource key (&'static str) → layout after the last pass that touched it.
    // Starts empty; missing entries are treated as VK_IMAGE_LAYOUT_UNDEFINED.
    let mut tracked: HashMap<&'static str, VkImageLayout> = HashMap::new();

    sorted_passes.into_iter().map(|pass| {
        let mut pre_barriers  = Vec::new();
        let mut post_barriers = Vec::new();

        // Collect all attachments the pass touches (reads then writes).
        // Using a chain avoids allocating an intermediate Vec.
        let all_attachments = pass.reads().iter().chain(pass.writes().iter());

        for att in all_attachments {
            let target_layout = pre_pass_layout(att.access);
            let current_layout = tracked
                .get(att.resource.0)
                .copied()
                .unwrap_or(VkImageLayout::VK_IMAGE_LAYOUT_UNDEFINED);

            if current_layout != target_layout {
                pre_barriers.push(ComputedBarrier {
                    target: to_barrier_target(att.resource),
                    new_layout: target_layout,
                });
                // Update tracker: resource is now in target_layout during this pass.
                tracked.insert(att.resource.0, target_layout);
            }
        }

        // Post-barriers: some accesses require a different final layout.
        for att in pass.writes() {
            if let Some(final_layout) = post_pass_layout(att.access) {
                post_barriers.push(ComputedBarrier {
                    target: to_barrier_target(att.resource),
                    new_layout: final_layout,
                });
                tracked.insert(att.resource.0, final_layout);
            }
        }

        CompiledPass { pass, pre_barriers, post_barriers }
    }).collect()
}

// ── Runtime barrier application ───────────────────────────────────────────────

/// Applies a single computed barrier to the command wrapper.
///
/// - Transient targets: the image is looked up in `registry` by `(id, frame)`.
/// - Swapchain target: the image is taken from `renderer_base.vk_swap_chain.images()[image_index]`.
///
/// In both cases, [`VkCommandWrapper::transition_image_layout`] reads the old
/// layout from `VkImage::current_layout` and updates it automatically after the barrier.
#[inline]
fn apply_barrier<'a>(
    vk_context: &VulkanContext,
    command_buffer: &ManagedCommandBuffer,
    barrier: &ComputedBarrier,
    registry: &RenderGraphRegistry,
    frame: usize,
    image_index: usize,
) {
    match barrier.target {
        BarrierTarget::Transient(id) => {
            let gpu_image = registry.get_from_id(id, frame);
            command_buffer.transition_image_layout(gpu_image, barrier.new_layout)
        }
        BarrierTarget::Swapchain => {
            let swap_chain = vk_context.swap_chain();
            command_buffer.transition_image_layout(&swap_chain.images()[image_index], barrier.new_layout)
        }
    }
}
