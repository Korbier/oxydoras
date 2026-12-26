use std::sync::Arc;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::VkExtent2D;
use oxydoras_vulkan::engine::vulkan_context::VulkanContext;
use oxydoras_vulkan::engine::vulkan_renderer::VulkanRenderer;
use crate::common::error::CoreError;
use crate::engine::services::asset_service::asset_service::AssetService;
use crate::engine::services::stat_service::stat_service::StatsService;
use crate::frame::frame_context::FrameContext;

pub trait RendererTrait {

    fn setup(&mut self, vulkan_context: Arc<VulkanContext>, asset_service: &mut AssetService) -> Result<(), CoreError>;
    fn destroy(&mut self, vulkan_context: Arc<VulkanContext>) -> Result<(), CoreError>;

    fn resize(&mut self, vulkan_context: Arc<VulkanContext>, new_extent: &VkExtent2D) -> Result<(), CoreError>;
    fn render(&mut self, vulkan_context: Arc<VulkanContext>, vk_renderer: &mut VulkanRenderer, _asset_service: &AssetService, frame_context: &mut FrameContext, stats_service: Arc<StatsService>) -> Result<(), CoreError>;

}