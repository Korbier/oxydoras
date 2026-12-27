//! Exemple : créer un device, ses queues, un buffer, une image, un shader et un layout de descriptors avec toolkit.
//!
//! `013_wrappers.rs` crée le device avec le wrapper `RawDevice`.

mod common;

use std::error::Error;
use std::ffi::CStr;
use std::sync::Mutex;

use common::load_vulkan;
use oxydoras_ext_vulkan::binding::constants::extensions::extension::{KHR_SURFACE_NAME, KHR_SWAPCHAIN_EXTENSION_NAME};
use oxydoras_ext_vulkan::binding::vk_extension::vk_debug_utils::vk_debug_utils_messenger_create_info_ext::VkDebugUtilsMessengerCallbackDataEXT;
use oxydoras_ext_vulkan::binding::vk_extension::vk_debug_utils::vk_flags::{VkDebugUtilsMessageSeverityFlagBitsEXT, VkDebugUtilsMessageTypeFlagBitsEXT};
use oxydoras_ext_vulkan::binding::vk_name::VkName;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkDescriptorType, VkFormat, VkImageViewType};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_descriptor_set_layout_binding::VkDescriptorSetLayoutBinding;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_flags::{VkBufferUsageFlags, VkImageAspectFlags, VkImageUsageFlags, VkShaderStageFlags};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_image_view_create_info::VkImageSubresourceRange;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_types::{VkBool32, VkExtent2D, VkExtent3D};
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::buffer::{Buffer, BufferDescription};
use oxydoras_ext_vulkan::toolkit::context::device::{Device, DeviceDescription};
use oxydoras_ext_vulkan::toolkit::context::instance::{DebuggerDescription, Instance, InstanceDescription};
use oxydoras_ext_vulkan::toolkit::context::physical_device::PhysicalDevice;
use oxydoras_ext_vulkan::toolkit::descriptor_set::descriptor_set_layout::DescriptorSetLayout;
use oxydoras_ext_vulkan::toolkit::image::sampler::{Sampler, SamplerDescription};
use oxydoras_ext_vulkan::toolkit::image::{Image, ImageDescription, ImageViewDescription};
use oxydoras_ext_vulkan::toolkit::memory::MemoryAccess;
use oxydoras_ext_vulkan::toolkit::pipeline::shader_module::ShaderModule;

const VERTEX_SHADER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/shaders/triangle.vert.spv");

/// Les fautes signalées par les validation layers.
static MESSAGES: Mutex<Vec<String>> = Mutex::new(Vec::new());

unsafe extern "system" fn receive(severity: VkDebugUtilsMessageSeverityFlagBitsEXT, _: VkDebugUtilsMessageTypeFlagBitsEXT, data: *const VkDebugUtilsMessengerCallbackDataEXT, _: *mut std::ffi::c_void) -> VkBool32 {
    let faults = VkDebugUtilsMessageSeverityFlagBitsEXT::VK_DEBUG_UTILS_MESSAGE_SEVERITY_WARNING_BIT_EXT | VkDebugUtilsMessageSeverityFlagBitsEXT::VK_DEBUG_UTILS_MESSAGE_SEVERITY_ERROR_BIT_EXT;
    if faults.contains(severity) {
        // SAFETY: Vulkan donne des pointeurs valides pendant l'appel.
        let message = unsafe { CStr::from_ptr((*data).p_message) };
        if let Ok(mut messages) = MESSAGES.lock() {
            messages.push(message.to_string_lossy().into_owned());
        }
    }
    VkBool32::VK_FALSE
}

#[test]
fn creates_a_device_and_its_queues() -> Result<(), VkError> {
    let vulkan = load_vulkan();
    assert!(Instance::has_validation_layers(&vulkan)?, "tous ces tests en ont besoin");
    // SAFETY: `receive` lit les paramètres pendant l'appel seulement, et n'appelle pas Vulkan.
    let debugger = unsafe { DebuggerDescription::new(receive) };
    let instance_description = InstanceDescription {
        application_name: c"test du device de toolkit",
        application_version: 1,
        extensions: &[VkName::new(KHR_SURFACE_NAME)],
        debugger: Some(debugger),
    };
    let instance = Instance::new(&vulkan, &instance_description)?;

    let extensions = [VkName::new(KHR_SWAPCHAIN_EXTENSION_NAME)];
    let options = [
        DeviceDescription::default(),
        DeviceDescription { extensions: &extensions, ..Default::default() },
        DeviceDescription { use_bindless_descriptor: true, ..Default::default() },
        DeviceDescription { use_sampler_anisotropy: true, ..Default::default() },
        DeviceDescription { use_multi_draw_indirect: true, ..Default::default() },
        DeviceDescription { use_draw_indirect_first_instance: true, ..Default::default() },
        DeviceDescription { prefer_draw_indirect: true, ..Default::default() },
    ];
    for option in options {
        let physical_device = PhysicalDevice::enumerate(&instance)?.into_iter().next().expect("aucun pilote Vulkan trouvé");
        if option.use_bindless_descriptor && !physical_device.supports_descriptor_indexing() {
            continue;
        }
        if option.use_sampler_anisotropy && !physical_device.supports_sampler_anisotropy() {
            continue;
        }
        if option.use_multi_draw_indirect && !physical_device.supports_multi_draw_indirect() {
            continue;
        }
        if option.use_draw_indirect_first_instance && !physical_device.supports_draw_indirect_first_instance() {
            continue;
        }

        // Seul `prefer_draw_indirect` active les deux options nécessaires, et seulement si le GPU les propose.
        let can_draw_indirect = option.prefer_draw_indirect && physical_device.supports_multi_draw_indirect() && physical_device.supports_draw_indirect_first_instance();

        // Une seule famille pour les quatre queues, comme sur un GPU intégré.
        let family = physical_device.raw().queue_families().iter().position(|family| family.properties.queue_flags.is_graphics()).expect("aucune queue graphique") as u32;
        let description = DeviceDescription {
            graphic_queue_family: family,
            transfer_queue_family: family,
            compute_queue_family: family,
            present_queue_family: family,
            ..option
        };

        let device = Device::new(physical_device, &description)?;
        assert_eq!(device.can_draw_indirect(), can_draw_indirect);

        for queue in [device.graphic_queue(), device.transfer_queue(), device.present_queue(), device.compute_queue()] {
            assert!(!queue.handle().is_null());
            queue.wait_idle()?;
        }

        // Chaque objet garde le device en vie : l'ordre dans lequel on les lâche ne compte pas.
        let description = BufferDescription::new(16, VkBufferUsageFlags::VK_BUFFER_USAGE_VERTEX_BUFFER_BIT);
        let mut buffer = Buffer::new(&device, &description, MemoryAccess::CpuWrite)?;
        assert!(!buffer.handle().is_null() && !buffer.raw_allocation().device_memory().is_null());
        let description = ImageDescription {
            format: VkFormat::VK_FORMAT_R8G8B8A8_UNORM,
            extent: VkExtent3D::from(VkExtent2D::new(4, 4)),
            usage: VkImageUsageFlags::VK_IMAGE_USAGE_SAMPLED_BIT,
            layers: 2,
            ..Default::default()
        };
        let image = Image::new(&device, &description, MemoryAccess::Gpu)?;
        assert!(!image.handle().is_null() && !image.raw_allocation().device_memory().is_null());
        assert!(!image.image_view()?.handle().is_null());

        // Une image de profondeur, seulement lue par un shader. Puis une image qui ne sert qu'à des copies : pas de vue.
        let copy = VkImageUsageFlags::VK_IMAGE_USAGE_TRANSFER_SRC_BIT | VkImageUsageFlags::VK_IMAGE_USAGE_TRANSFER_DST_BIT;
        let cases = [(VkFormat::VK_FORMAT_D16_UNORM, VkImageUsageFlags::VK_IMAGE_USAGE_SAMPLED_BIT, true), (VkFormat::VK_FORMAT_R8G8B8A8_UNORM, copy, false)];
        for (format, usage, has_view) in cases {
            let image = Image::new(&device, &ImageDescription { format, usage, ..description }, MemoryAccess::Gpu)?;
            assert_eq!(image.image_view().is_ok(), has_view, "{format:?}");
        }

        // Une vue sur la deuxième couche seulement, qui survit à l'image.
        let description = ImageViewDescription {
            view_type: VkImageViewType::VK_IMAGE_VIEW_TYPE_2D,
            image_subresource_range: VkImageSubresourceRange {
                aspect_mask: VkImageAspectFlags::VK_IMAGE_ASPECT_COLOR_BIT,
                base_array_layer: 1,
                layer_count: 1,
                level_count: 1,
                ..Default::default()
            },
        };
        let view = image.create_view(&description)?;

        // L'anisotropie doit être activée sur le device, sinon les validation layers le signalent.
        let sampler = Sampler::new(&device, &SamplerDescription { max_anisotropy: option.use_sampler_anisotropy.then_some(4.0), ..Default::default() })?;

        let shader = ShaderModule::new(&device, VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT, VERTEX_SHADER)?;
        assert!(!shader.handle().is_null());

        // Du texte, dont la taille n'est pas un multiple de 4 : ce n'est pas du SPIR-V.
        let path = std::env::temp_dir().join(format!("oxydoras-shader-{}.spv", std::process::id()));
        std::fs::write(&path, b"12345").expect("écriture du fichier");
        let result = ShaderModule::new(&device, VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT, &path);
        let _ = std::fs::remove_file(&path);
        assert!(matches!(result, Err(VkError::ShaderModuleFileError { .. })));

        // Le code source au lieu du SPIR-V, avec une taille multiple de 4 : refusé ici, au lieu d'un crash à la création du pipeline.
        std::fs::write(&path, b"void main() { gl_Position = 0; }").expect("écriture du fichier");
        let result = ShaderModule::new(&device, VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT, &path);
        let _ = std::fs::remove_file(&path);
        assert!(matches!(result, Err(VkError::ShaderModuleInvalidSpirv)));

        // Le message donne le chemin, et `source()` la cause.
        let error = ShaderModule::new(&device, VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT, "missing.spv").unwrap_err();
        assert!(error.to_string().contains("missing.spv"));
        let cause = error.source().and_then(|cause| cause.downcast_ref::<std::io::Error>()).expect("la cause");
        assert_eq!(cause.kind(), std::io::ErrorKind::NotFound);

        // Des types mélangés : en bindless, tous ne peuvent pas changer après le bind.
        let types = [VkDescriptorType::VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER, VkDescriptorType::VK_DESCRIPTOR_TYPE_STORAGE_BUFFER, VkDescriptorType::VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER, VkDescriptorType::VK_DESCRIPTOR_TYPE_STORAGE_IMAGE];
        let bindings: Vec<_> = (0..)
            .zip(types)
            .map(|(binding, descriptor_type)| VkDescriptorSetLayoutBinding::default().binding(binding).descriptor_type(descriptor_type).descriptor_count(4).stage_flags(VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT))
            .collect();
        let layout = if option.use_bindless_descriptor {
            DescriptorSetLayout::bindless(&device, &bindings)?
        } else {
            DescriptorSetLayout::new(&device, &bindings)?
        };
        assert!(!layout.handle().is_null() && layout.bindings().len() == types.len());

        drop(device);
        drop(image);
        drop(view);
        drop(sampler);
        drop(shader);
        drop(layout);

        assert!(matches!(buffer.write(&[1.0f32]), Err(VkError::BufferNotMapped)));
        buffer.map()?;
        buffer.write(&[1.0f32, 2.0, 3.0, 4.0])?;
        buffer.write_at(1, &[5u32])?; // une adresse impaire convient, la copie se fait en octets
        let size = buffer.size();
        assert_eq!(size, 16); // celle demandée, même si la mémoire réservée est plus grande
        assert!(matches!(buffer.write_at(size, &[0u8]), Err(VkError::BufferWriteOutOfBounds { .. })));
        assert!(matches!(buffer.write_at(u64::MAX, &[0u8]), Err(VkError::BufferWriteOutOfBounds { .. })));
        drop(buffer);
    }

    drop(instance);

    let messages = MESSAGES.lock().unwrap();
    assert!(messages.is_empty(), "les validation layers signalent :\n{}", messages.join("\n"));
    Ok(())
}

/// Sans pilote : tous les GPU n'acceptent pas les formats qui ont un stencil.
#[test]
fn selects_the_view_aspect() {
    let aspect = Image::default_view_aspect;
    assert_eq!(aspect(VkFormat::VK_FORMAT_R8G8B8A8_UNORM), VkImageAspectFlags::VK_IMAGE_ASPECT_COLOR_BIT);
    assert_eq!(aspect(VkFormat::VK_FORMAT_D32_SFLOAT), VkImageAspectFlags::VK_IMAGE_ASPECT_DEPTH_BIT);
    assert_eq!(aspect(VkFormat::VK_FORMAT_S8_UINT), VkImageAspectFlags::VK_IMAGE_ASPECT_STENCIL_BIT);
    assert_eq!(aspect(VkFormat::VK_FORMAT_D24_UNORM_S8_UINT), VkImageAspectFlags::VK_IMAGE_ASPECT_DEPTH_BIT);
}
