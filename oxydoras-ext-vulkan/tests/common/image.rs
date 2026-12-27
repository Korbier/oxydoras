use oxydoras_ext_vulkan::binding::VkVoidResult;
use oxydoras_ext_vulkan::binding::vk_vulkan::VkVulkan;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_buffer_memory_barrier::VkBufferMemoryBarrier;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkFormat, VkImageLayout};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_flags::{VkAccessFlags, VkBufferUsageFlags, VkDependencyFlags, VkImageAspectFlags, VkImageUsageFlags, VkMemoryPropertyFlags, VkPipelineStageFlags};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_image_create_info::VkImageCreateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_image_view_create_info::{VkImageSubresourceRange, VkImageViewCreateInfo};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_types::{VkBufferImageCopy, VkExtent2D, VkExtent3D, VkImageSubresourceLayers, VkMemoryRequirements};

use super::{Buffer, TestContext, check};

/// Une image dans laquelle on dessine, à la place d'une fenêtre.
pub struct Image {
    pub handle: VkNonDispatchableHandle,
    pub view: VkNonDispatchableHandle,
    pub size: VkExtent2D,
    memory: VkNonDispatchableHandle,
}

impl Image {
    /// 4 octets par pixel, sans conversion sRGB : une couleur de 1.0 donne exactement 255.
    pub const FORMAT: VkFormat = VkFormat::VK_FORMAT_R8G8B8A8_UNORM;

    pub fn new(context: &TestContext, size: VkExtent2D) -> Self {
        let vk = context.vulkan.v1_0();
        let device = &context.device;

        let info = VkImageCreateInfo::default().format(Self::FORMAT).extent(VkExtent3D::from(size)).usage(VkImageUsageFlags::VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT | VkImageUsageFlags::VK_IMAGE_USAGE_TRANSFER_SRC_BIT);
        let mut handle = VkNonDispatchableHandle::null();
        check(unsafe { vk.vk_create_image(device, &info, &mut handle) }, "vkCreateImage");

        // DEVICE_LOCAL : la mémoire la plus rapide pour le GPU. Le CPU n'y a pas forcément accès.
        let mut requirements = VkMemoryRequirements::default();
        unsafe { vk.vk_get_image_memory_requirements(device, handle, &mut requirements) };
        let memory = context.allocate(&requirements, VkMemoryPropertyFlags::VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT);
        check(unsafe { vk.vk_bind_image_memory(device, handle, memory, 0) }, "vkBindImageMemory");

        let info = VkImageViewCreateInfo::default().image(handle).format(Self::FORMAT).subresource_range(VkImageSubresourceRange { aspect_mask: VkImageAspectFlags::VK_IMAGE_ASPECT_COLOR_BIT, ..Default::default() });
        let mut view = VkNonDispatchableHandle::null();
        check(unsafe { vk.vk_create_image_view(device, &info, &mut view) }, "vkCreateImageView");

        Self { handle, view, size, memory }
    }

    /// Relit les pixels RVBA, ligne par ligne depuis le haut.
    ///
    /// L'image doit être dans la disposition `TRANSFER_SRC_OPTIMAL`.
    pub fn read_pixels(&self, context: &TestContext) -> Vec<[u8; 4]> {
        let (width, height) = (self.size.width(), self.size.height());
        let buffer = Buffer::new(context, u64::from(width) * u64::from(height) * 4, VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_DST_BIT);
        let region = VkBufferImageCopy {
            image_subresource: VkImageSubresourceLayers { aspect_mask: VkImageAspectFlags::VK_IMAGE_ASPECT_COLOR_BIT, layer_count: 1, ..Default::default() },
            image_extent: VkExtent3D::from(self.size),
            ..Default::default()
        };

        context.execute(|commands| {
            copy_image_to_buffer(&context.vulkan, &context.instance, commands, self.handle, buffer.handle, &region);
            let barrier = VkBufferMemoryBarrier::default().src_access_mask(VkAccessFlags::VK_ACCESS_TRANSFER_WRITE_BIT).dst_access_mask(VkAccessFlags::VK_ACCESS_HOST_READ_BIT).buffer(buffer.handle).size(buffer.size);
            unsafe { context.vulkan.v1_0().vk_cmd_pipeline_barrier(commands, VkPipelineStageFlags::VK_PIPELINE_STAGE_TRANSFER_BIT, VkPipelineStageFlags::VK_PIPELINE_STAGE_HOST_BIT, VkDependencyFlags::empty(), &[], &[barrier], &[]) };
        });

        let pixels = buffer.read().as_chunks::<4>().0.to_vec();
        buffer.destroy(context);
        pixels
    }

    pub fn destroy(self, context: &TestContext) {
        let vk = context.vulkan.v1_0();
        unsafe {
            vk.vk_destroy_image_view(&context.device, self.view);
            vk.vk_destroy_image(&context.device, self.handle);
            vk.vk_free_memory(&context.device, self.memory);
        }
    }
}

type CmdCopyImageToBuffer = unsafe extern "system" fn(VkHandle, VkNonDispatchableHandle, VkImageLayout, VkNonDispatchableHandle, u32, *const VkBufferImageCopy);

/// `vkCmdCopyImageToBuffer`, que le binding ne propose pas encore : elle est chargée à la main.
///
/// L'image doit être dans la disposition `TRANSFER_SRC_OPTIMAL`.
pub fn copy_image_to_buffer(vulkan: &VkVulkan, instance: &VkHandle, commands: &VkHandle, image: VkNonDispatchableHandle, buffer: VkNonDispatchableHandle, region: &VkBufferImageCopy) {
    let function = unsafe { vulkan.v1_0().vk_get_instance_proc_addr(instance, c"vkCmdCopyImageToBuffer") };

    // SAFETY: le type est la signature de la commande, et `region` vit pendant l'appel.
    unsafe {
        let function = std::mem::transmute::<VkVoidResult, Option<CmdCopyImageToBuffer>>(function).expect("vkCmdCopyImageToBuffer est absente");

        function(*commands, image, VkImageLayout::VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL, buffer, 1, region);
    }
}
