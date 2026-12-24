//! Exemple : créer un device, ses queues, un buffer, une image, un shader et un layout de descriptors avec toolkit.
//!
//! `013_wrappers.rs` crée le device avec le wrapper `RawDevice`.

mod commun;

use std::error::Error;
use std::ffi::CStr;
use std::sync::{Arc, Mutex};

use commun::charger_vulkan;
use oxydoras_vulkan::binding::constants::extensions::extension::{EXT_DEBUG_UTILS_NAME, KHR_SURFACE_NAME, KHR_SWAPCHAIN_EXTENSION_NAME};
use oxydoras_vulkan::binding::constants::layers::LAYER_KHRONOS_VALIDATION_NAME;
use oxydoras_vulkan::binding::constants::versions::VK_VERSION_1_3;
use oxydoras_vulkan::binding::vk_extension::vk_debug_utils::vk_debug_utils_messenger_create_info_ext::VkDebugUtilsMessengerCallbackDataEXT;
use oxydoras_vulkan::binding::vk_extension::vk_debug_utils::vk_flags::{VkDebugUtilsMessageSeverityFlagBitsEXT, VkDebugUtilsMessageTypeFlagBitsEXT};
use oxydoras_vulkan::binding::vk_name::VkName;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkDescriptorType, VkFormat, VkImageViewType};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_descriptor_set_layout_binding::VkDescriptorSetLayoutBinding;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_flags::{VkBufferUsageFlags, VkImageAspectFlags, VkImageUsageFlags, VkShaderStageFlags};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_image_view_create_info::VkImageSubresourceRange;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::{VkBool32, VkExtent2D, VkExtent3D};
use oxydoras_vulkan::errors::vk_error::VkError;
use oxydoras_vulkan::toolkit::buffer::Buffer;
use oxydoras_vulkan::toolkit::context::device::{Device, DeviceDescription};
use oxydoras_vulkan::toolkit::context::physical_device::PhysicalDevice;
use oxydoras_vulkan::toolkit::descriptor_set::descriptor_set_layout::DescriptorSetLayout;
use oxydoras_vulkan::toolkit::image::Image;
use oxydoras_vulkan::toolkit::shader_module::ShaderModule;
use oxydoras_vulkan::wrappers::{MemoryAccess, RawBufferDescription, RawDebugger, RawDebuggerDescription, RawImageDescription, RawImageViewDescription, RawInstance, RawInstanceDescription, RawSampler, RawSamplerDescription};

const VERTEX_SHADER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/shaders/triangle.vert.spv");

/// Les fautes signalées par les validation layers.
static MESSAGES: Mutex<Vec<String>> = Mutex::new(Vec::new());

unsafe extern "system" fn recevoir(severite: VkDebugUtilsMessageSeverityFlagBitsEXT, _: VkDebugUtilsMessageTypeFlagBitsEXT, donnees: *const VkDebugUtilsMessengerCallbackDataEXT, _: *mut std::ffi::c_void) -> VkBool32 {
    let fautes = VkDebugUtilsMessageSeverityFlagBitsEXT::VK_DEBUG_UTILS_MESSAGE_SEVERITY_WARNING_BIT_EXT | VkDebugUtilsMessageSeverityFlagBitsEXT::VK_DEBUG_UTILS_MESSAGE_SEVERITY_ERROR_BIT_EXT;
    if fautes.contains(severite) {
        // SAFETY: Vulkan donne des pointeurs valides pendant l'appel.
        let message = unsafe { CStr::from_ptr((*donnees).p_message) };
        if let Ok(mut messages) = MESSAGES.lock() {
            messages.push(message.to_string_lossy().into_owned());
        }
    }
    VkBool32::VK_FALSE
}

#[test]
fn cree_un_device_et_ses_queues() -> Result<(), VkError> {
    let description = RawInstanceDescription {
        enabled_extension: vec![VkName::new(EXT_DEBUG_UTILS_NAME), VkName::new(KHR_SURFACE_NAME)],
        enabled_layers: vec![VkName::new(LAYER_KHRONOS_VALIDATION_NAME)],
        application_name: c"test du device de toolkit",
        application_version: 1,
        engine_name: c"oxydoras",
        engine_version: 1,
        api_version: VK_VERSION_1_3,
        debugger: None,
    };
    let vulkan = charger_vulkan();
    let instance = Arc::new(RawInstance::new(&vulkan, &description)?);
    // SAFETY: `recevoir` lit les paramètres pendant l'appel seulement, et n'appelle pas Vulkan.
    let debugger = RawDebugger::new(&instance, &unsafe { RawDebuggerDescription::new(recevoir) })?;

    let extensions = [VkName::new(KHR_SWAPCHAIN_EXTENSION_NAME)];
    let options = [
        DeviceDescription::default(),
        DeviceDescription { extensions: &extensions, ..Default::default() },
        DeviceDescription { use_bindless_descriptor: true, ..Default::default() },
        DeviceDescription { use_dynamic_rendering: true, ..Default::default() },
        DeviceDescription { use_synchronization2: true, ..Default::default() },
        DeviceDescription { use_sampler_anisotropy: true, ..Default::default() },
        DeviceDescription { use_multi_draw_indirect: true, ..Default::default() },
        DeviceDescription { use_draw_indirect_first_instance: true, ..Default::default() },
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

        // Une seule famille pour les quatre queues, comme sur un GPU intégré.
        let famille = physical_device.raw_physical_device().queue_families().iter().position(|famille| famille.properties.queue_flags.is_graphics()).expect("aucune queue graphique") as u32;
        let description = DeviceDescription {
            graphic_queue_family: famille,
            transfer_queue_family: famille,
            compute_queue_family: famille,
            present_queue_family: famille,
            ..option
        };

        let device = Device::new(physical_device, &description)?;

        for queue in [device.graphic_queue(), device.transfer_queue(), device.present_queue(), device.compute_queue()] {
            assert!(!queue.handle().is_null());
            queue.wait_idle()?;
        }

        // Chaque objet garde le device en vie : l'ordre dans lequel on les lâche ne compte pas.
        let description = RawBufferDescription::new(16, VkBufferUsageFlags::VK_BUFFER_USAGE_VERTEX_BUFFER_BIT);
        let mut buffer = Buffer::new(&device, &description, MemoryAccess::CpuWrite)?;
        assert!(!buffer.handle().is_null() && !buffer.raw_allocation().device_memory().is_null());
        let description = RawImageDescription {
            format: VkFormat::VK_FORMAT_R8G8B8A8_UNORM,
            extent: VkExtent3D::from(VkExtent2D::new(4, 4)),
            usage: VkImageUsageFlags::VK_IMAGE_USAGE_SAMPLED_BIT,
            layers: 2,
            ..Default::default()
        };
        let image = Image::new(&device, &description, MemoryAccess::Gpu)?;
        assert!(!image.handle().is_null() && !image.raw_allocation().device_memory().is_null());
        assert!(!image.raw_image_view()?.handle().is_null());

        // Une image de profondeur, seulement lue par un shader. Puis une image qui ne sert qu'à des copies : pas de vue.
        let copie = VkImageUsageFlags::VK_IMAGE_USAGE_TRANSFER_SRC_BIT | VkImageUsageFlags::VK_IMAGE_USAGE_TRANSFER_DST_BIT;
        let cas = [(VkFormat::VK_FORMAT_D16_UNORM, VkImageUsageFlags::VK_IMAGE_USAGE_SAMPLED_BIT, true), (VkFormat::VK_FORMAT_R8G8B8A8_UNORM, copie, false)];
        for (format, usage, avec_vue) in cas {
            let image = Image::new(&device, &RawImageDescription { format, usage, ..description }, MemoryAccess::Gpu)?;
            assert_eq!(image.raw_image_view().is_ok(), avec_vue, "{format:?}");
        }

        // Une vue sur la deuxième couche seulement, qui survit à l'image.
        let description = RawImageViewDescription {
            view_type: VkImageViewType::VK_IMAGE_VIEW_TYPE_2D,
            image_subresource_range: VkImageSubresourceRange {
                aspect_mask: VkImageAspectFlags::VK_IMAGE_ASPECT_COLOR_BIT,
                base_array_layer: 1,
                layer_count: 1,
                level_count: 1,
                ..Default::default()
            },
        };
        let vue = image.create_view(&description)?;

        // L'anisotropie doit être activée sur le device, sinon les validation layers le signalent.
        let sampler = RawSampler::new(device.raw(), &RawSamplerDescription { max_anisotropy: option.use_sampler_anisotropy.then_some(4.0), ..Default::default() })?;

        let shader = ShaderModule::new(&device, VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT, VERTEX_SHADER)?;
        assert!(!shader.handle().is_null());

        // Du texte, dont la taille n'est pas un multiple de 4 : ce n'est pas du SPIR-V.
        let chemin = std::env::temp_dir().join(format!("oxydoras-shader-{}.spv", std::process::id()));
        std::fs::write(&chemin, b"12345").expect("écriture du fichier");
        let resultat = ShaderModule::new(&device, VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT, &chemin);
        let _ = std::fs::remove_file(&chemin);
        assert!(matches!(resultat, Err(VkError::ShaderModuleFileError { .. })));

        // Le code source au lieu du SPIR-V, avec une taille multiple de 4 : refusé ici, au lieu d'un crash à la création du pipeline.
        std::fs::write(&chemin, b"void main() { gl_Position = 0; }").expect("écriture du fichier");
        let resultat = ShaderModule::new(&device, VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT, &chemin);
        let _ = std::fs::remove_file(&chemin);
        assert!(matches!(resultat, Err(VkError::ShaderModuleInvalidSpirv)));

        // Le message donne le chemin, et `source()` la cause.
        let erreur = ShaderModule::new(&device, VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT, "absent.spv").unwrap_err();
        assert!(erreur.to_string().contains("absent.spv"));
        let cause = erreur.source().and_then(|cause| cause.downcast_ref::<std::io::Error>()).expect("la cause");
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
        drop(vue);
        drop(sampler);
        drop(shader);
        drop(layout);

        assert!(matches!(buffer.write(&[1.0f32]), Err(VkError::BufferNotMapped)));
        buffer.map()?;
        buffer.write(&[1.0f32, 2.0, 3.0, 4.0])?;
        buffer.write_at(1, &[5u32])?; // une adresse impaire convient, la copie se fait en octets
        let taille = buffer.raw_buffer().size();
        assert_eq!(taille, 16); // celle demandée, même si la mémoire réservée est plus grande
        assert!(matches!(buffer.write_at(taille, &[0u8]), Err(VkError::BufferWriteOutOfBounds { .. })));
        assert!(matches!(buffer.write_at(u64::MAX, &[0u8]), Err(VkError::BufferWriteOutOfBounds { .. })));
        drop(buffer);
    }

    drop(debugger);
    drop(instance);

    let messages = MESSAGES.lock().unwrap();
    assert!(messages.is_empty(), "les validation layers signalent :\n{}", messages.join("\n"));
    Ok(())
}

/// Sans pilote : tous les GPU n'acceptent pas les formats qui ont un stencil.
#[test]
fn choisit_l_aspect_de_la_vue() {
    let aspect = Image::default_view_aspect;
    assert_eq!(aspect(VkFormat::VK_FORMAT_R8G8B8A8_UNORM), VkImageAspectFlags::VK_IMAGE_ASPECT_COLOR_BIT);
    assert_eq!(aspect(VkFormat::VK_FORMAT_D32_SFLOAT), VkImageAspectFlags::VK_IMAGE_ASPECT_DEPTH_BIT);
    assert_eq!(aspect(VkFormat::VK_FORMAT_S8_UINT), VkImageAspectFlags::VK_IMAGE_ASPECT_STENCIL_BIT);
    assert_eq!(aspect(VkFormat::VK_FORMAT_D24_UNORM_S8_UINT), VkImageAspectFlags::VK_IMAGE_ASPECT_DEPTH_BIT);
}
