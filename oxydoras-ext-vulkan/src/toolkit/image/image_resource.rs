use std::cell::Cell;
use crate::binding::vk_vulkan_1_0::vk_constants::{VkFormat, VkImageLayout};
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;

/// Une image dont toolkit suit la disposition (layout) : une [`Image`](crate::toolkit::image::Image), ou une
/// [`SwapChainImage`](crate::toolkit::swap_chain::swap_chain_image::SwapChainImage).
///
/// La disposition change quand le GPU exécute une barrière, mais son suivi change dès que `CommandBuffer` l'enregistre. Les deux
/// concordent si chaque command buffer est envoyé une seule fois, dans l'ordre d'enregistrement. Un command buffer enregistré
/// puis abandonné, ou envoyé deux fois, rend le suivi faux : les validation layers le signalent à l'envoi.
///
/// Le suivi vaut pour toute l'image. Il ne permet pas de donner une disposition différente à chaque niveau de mipmap.
pub trait ImageResource {
    fn handle(&self) -> VkNonDispatchableHandle;
    fn format(&self) -> VkFormat;
    fn layers(&self) -> u32;
    fn mip_levels(&self) -> u32;
    fn tracked_layout(&self) -> &TrackedLayout;

    /// La disposition après les commandes déjà enregistrées.
    fn current_layout(&self) -> VkImageLayout {
        self.tracked_layout().get()
    }
}

/// La disposition suivie d'une image. Seul `CommandBuffer::transition_image_layout` la change.
#[derive(Debug)]
pub struct TrackedLayout(Cell<VkImageLayout>);

impl TrackedLayout {
    /// Pour une image neuve : son contenu et sa disposition sont indéfinis.
    pub(crate) fn undefined() -> Self {
        Self(Cell::new(VkImageLayout::VK_IMAGE_LAYOUT_UNDEFINED))
    }

    pub fn get(&self) -> VkImageLayout {
        self.0.get()
    }

    pub(crate) fn set(&self, layout: VkImageLayout) {
        self.0.set(layout);
    }
}
