use oxydoras_vulkan::binding::VkVoidResult;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_buffer_memory_barrier::VkBufferMemoryBarrier;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkFormat, VkImageLayout};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_flags::{
    VkAccessFlags, VkBufferUsageFlags, VkDependencyFlags, VkImageAspectFlags, VkImageUsageFlags, VkMemoryPropertyFlags,
    VkPipelineStageFlags,
};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_image_create_info::VkImageCreateInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_image_view_create_info::{VkImageSubresourceRange, VkImageViewCreateInfo};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::{
    VkBufferImageCopy, VkExtent2D, VkExtent3D, VkImageSubresourceLayers, VkMemoryRequirements,
};

use super::{Buffer, Contexte, verifier};

/// Une image dans laquelle on dessine, à la place d'une fenêtre.
pub struct Image {
    pub handle: VkNonDispatchableHandle,
    pub view: VkNonDispatchableHandle,
    pub taille: VkExtent2D,
    memoire: VkNonDispatchableHandle,
}

impl Image {
    /// 4 octets par pixel, sans conversion sRGB : une couleur de 1.0 donne exactement 255.
    pub const FORMAT: VkFormat = VkFormat::VK_FORMAT_R8G8B8A8_UNORM;

    pub fn new(contexte: &Contexte, taille: VkExtent2D) -> Self {
        let vk = contexte.vulkan.v1_0();
        let device = &contexte.device;

        let info = VkImageCreateInfo::default().format(Self::FORMAT).extent(VkExtent3D::from(taille)).usage(
            VkImageUsageFlags::VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT | VkImageUsageFlags::VK_IMAGE_USAGE_TRANSFER_SRC_BIT,
        );
        let mut handle = VkNonDispatchableHandle::null();
        verifier(vk.vk_create_image(device, &info, &mut handle), "vkCreateImage");

        // DEVICE_LOCAL : la mémoire la plus rapide pour le GPU. Le CPU n'y a pas forcément accès.
        let mut besoins = VkMemoryRequirements::default();
        vk.vk_get_image_memory_requirements(device, handle, &mut besoins);
        let memoire = contexte.allouer(&besoins, VkMemoryPropertyFlags::VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT);
        verifier(vk.vk_bind_image_memory(device, handle, memoire, 0), "vkBindImageMemory");

        let info = VkImageViewCreateInfo {
            image: handle.0,
            format: Self::FORMAT,
            subresource_range: VkImageSubresourceRange {
                aspect_mask: VkImageAspectFlags::VK_IMAGE_ASPECT_COLOR_BIT,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut view = VkNonDispatchableHandle::null();
        verifier(vk.vk_create_image_view(device, &info, &mut view), "vkCreateImageView");

        Self { handle, view, taille, memoire }
    }

    /// Relit les pixels RVBA, ligne par ligne depuis le haut.
    ///
    /// L'image doit être dans la disposition `TRANSFER_SRC_OPTIMAL`.
    pub fn lire_pixels(&self, contexte: &Contexte) -> Vec<[u8; 4]> {
        let (largeur, hauteur) = (self.taille.width(), self.taille.height());
        let buffer = Buffer::new(
            contexte,
            u64::from(largeur) * u64::from(hauteur) * 4,
            VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_DST_BIT,
        );
        let region = VkBufferImageCopy {
            image_subresource: VkImageSubresourceLayers {
                aspect_mask: VkImageAspectFlags::VK_IMAGE_ASPECT_COLOR_BIT,
                layer_count: 1,
                ..Default::default()
            },
            image_extent: VkExtent3D::from(self.taille),
            ..Default::default()
        };

        contexte.executer(|commandes| {
            copier_image_vers_buffer(contexte, commandes, self.handle, buffer.handle, &region);
            let barriere = VkBufferMemoryBarrier {
                src_access_mask: VkAccessFlags::VK_ACCESS_TRANSFER_WRITE_BIT,
                dst_access_mask: VkAccessFlags::VK_ACCESS_HOST_READ_BIT,
                buffer: buffer.handle,
                size: buffer.taille,
                ..Default::default()
            };
            contexte.vulkan.v1_0().vk_cmd_pipeline_barrier(
                commandes,
                VkPipelineStageFlags::VK_PIPELINE_STAGE_TRANSFER_BIT,
                VkPipelineStageFlags::VK_PIPELINE_STAGE_HOST_BIT,
                VkDependencyFlags::empty(),
                &[],
                &[barriere],
                &[],
            );
        });

        let pixels = buffer.lire().chunks_exact(4).map(|pixel| [pixel[0], pixel[1], pixel[2], pixel[3]]).collect();
        buffer.detruire(contexte);
        pixels
    }

    pub fn detruire(self, contexte: &Contexte) {
        let vk = contexte.vulkan.v1_0();
        vk.vk_destroy_image_view(&contexte.device, self.view);
        vk.vk_destroy_image(&contexte.device, self.handle);
        vk.vk_free_memory(&contexte.device, self.memoire);
    }
}

type CmdCopyImageToBuffer = unsafe extern "system" fn(
    VkHandle,
    VkNonDispatchableHandle,
    VkImageLayout,
    VkNonDispatchableHandle,
    u32,
    *const VkBufferImageCopy,
);

/// `vkCmdCopyImageToBuffer`, que le binding ne propose pas encore : elle est chargée à la main.
fn copier_image_vers_buffer(
    contexte: &Contexte,
    commandes: &VkHandle,
    image: VkNonDispatchableHandle,
    buffer: VkNonDispatchableHandle,
    region: &VkBufferImageCopy,
) {
    let fonction = contexte.vulkan.v1_0().vk_get_instance_proc_addr(&contexte.instance, c"vkCmdCopyImageToBuffer");
    // SAFETY: le type est la signature de la commande, et `region` vit pendant l'appel.
    unsafe {
        let fonction = std::mem::transmute::<VkVoidResult, Option<CmdCopyImageToBuffer>>(fonction)
            .expect("vkCmdCopyImageToBuffer est absente");
        fonction(*commandes, image, VkImageLayout::VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL, buffer, 1, region);
    }
}
