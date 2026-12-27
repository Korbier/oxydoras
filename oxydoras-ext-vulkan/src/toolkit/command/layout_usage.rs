use crate::binding::vk_vulkan_1_0::vk_constants::VkImageLayout;
use crate::binding::vk_vulkan_1_0::vk_flags::{VkAccessFlags, VkPipelineStageFlags};

/// Les étapes du pipeline et les accès mémoire que cite une barrière.
pub(super) type Usage = (VkPipelineStageFlags, VkAccessFlags);

/// Ce que doit attendre la barrière qui passe de `from` à `to`, puis ce qui doit l'attendre. `None` s'il n'en faut pas.
pub(super) fn barrier_usages(from: VkImageLayout, to: VkImageLayout) -> Option<(Usage, Usage)> {
    // Deux lectures de suite ne se gênent pas. Dès qu'il y a une écriture, il faut une barrière, même sans changement.
    if from == to && matches!(to, VkImageLayout::VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL | VkImageLayout::VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL) {
        return None;
    }

    let destination = layout_usage(to);
    let source = match from {
        // Rien à attendre pour une image neuve. Une image du swapchain attend un sémaphore, à l'étape donnée à l'envoi : partir
        // de la même étape place la barrière après lui. `TOP_OF_PIPE` la laisserait passer avant.
        VkImageLayout::VK_IMAGE_LAYOUT_UNDEFINED | VkImageLayout::VK_IMAGE_LAYOUT_PRESENT_SRC_KHR => (destination.0, VkAccessFlags::empty()),
        _ => layout_usage(from),
    };
    Some((source, destination))
}

/// Les étapes et les accès qui se servent d'une image dans cette disposition.
///
/// Un shader est ici un vertex ou un fragment shader. Le compute shader devra être ajouté le jour où il servira.
fn layout_usage(layout: VkImageLayout) -> Usage {
    type L = VkImageLayout;
    type S = VkPipelineStageFlags;
    type A = VkAccessFlags;
    let shaders = S::VK_PIPELINE_STAGE_VERTEX_SHADER_BIT | S::VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT;
    // Selon le shader, le test de profondeur se fait avant ou après lui.
    let depth_tests = S::VK_PIPELINE_STAGE_EARLY_FRAGMENT_TESTS_BIT | S::VK_PIPELINE_STAGE_LATE_FRAGMENT_TESTS_BIT;
    let depth_access = A::VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT | A::VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT;

    match layout {
        // La lecture sert à `LOAD_OP_LOAD` et à la transparence.
        L::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL => (S::VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT, A::VK_ACCESS_COLOR_ATTACHMENT_READ_BIT | A::VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT),
        L::VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL => (depth_tests, depth_access),
        // L'écriture aussi : `STORE_OP_STORE` en fait une, même en lecture seule.
        L::VK_IMAGE_LAYOUT_DEPTH_STENCIL_READ_ONLY_OPTIMAL => (depth_tests | shaders, depth_access | A::VK_ACCESS_SHADER_READ_BIT),
        L::VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL => (shaders, A::VK_ACCESS_SHADER_READ_BIT),
        L::VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL => (S::VK_PIPELINE_STAGE_TRANSFER_BIT, A::VK_ACCESS_TRANSFER_READ_BIT),
        L::VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL => (S::VK_PIPELINE_STAGE_TRANSFER_BIT, A::VK_ACCESS_TRANSFER_WRITE_BIT),
        // La présentation attend un sémaphore, pas la barrière.
        L::VK_IMAGE_LAYOUT_PRESENT_SRC_KHR => (S::VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT, A::empty()),
        // Toujours juste, mais bloque tout le GPU.
        _ => (S::VK_PIPELINE_STAGE_ALL_COMMANDS_BIT, A::VK_ACCESS_MEMORY_READ_BIT | A::VK_ACCESS_MEMORY_WRITE_BIT),
    }
}
