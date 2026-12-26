use std::sync::Arc;
use oxydoras_core::common::error::CoreError;
use oxydoras_core::engine::services::asset_service::asset_service::AssetService;
use oxydoras_core::engine::services::renderer_service::renderer_trait::RendererTrait;
use oxydoras_core::engine::services::stat_service::stat_service::StatsService;
use oxydoras_core::frame::frame_context::FrameContext;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::VkExtent2D;
use oxydoras_vulkan::engine::vulkan_context::VulkanContext;
use oxydoras_vulkan::engine::vulkan_renderer::VulkanRenderer;

pub struct ExampleRenderer;

impl RendererTrait for ExampleRenderer {

    fn setup(&mut self, _vulkan_context: Arc<VulkanContext>, _asset_service: &AssetService) -> Result<(), CoreError> {
        Ok(())
    }

    fn destroy(&mut self, _vulkan_context: Arc<VulkanContext>) -> Result<(), CoreError> {
        Ok(())
    }

    fn resize(&mut self, _vulkan_context: Arc<VulkanContext>, _new_extent: &VkExtent2D) -> Result<(), CoreError> {
        Ok(())
    }

    fn render(&mut self, _vulkan_context: Arc<VulkanContext>, _vk_renderer: &mut VulkanRenderer, _asset_service: &AssetService, _frame_context: &mut FrameContext, _stats_service: Arc<StatsService>) -> Result<(), CoreError> {
        Ok(())
    }

}