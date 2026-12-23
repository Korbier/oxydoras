//! Exemple : créer les objets de Vulkan avec les wrappers, de l'instance au pipeline.
//!
//! `006_triangle.rs` fait la même chose avec le binding seul.

mod commun;

use std::ffi::CStr;
use std::sync::{Arc, Mutex};

use commun::charger_vulkan;
use oxydoras_vulkan::binding::constants::extensions::extension::EXT_DEBUG_UTILS_NAME;
use oxydoras_vulkan::binding::constants::layers::LAYER_KHRONOS_VALIDATION_NAME;
use oxydoras_vulkan::binding::constants::versions::VK_VERSION_1_3;
use oxydoras_vulkan::binding::vk_extension::vk_debug_utils::vk_debug_utils_messenger_create_info_ext::VkDebugUtilsMessengerCallbackDataEXT;
use oxydoras_vulkan::binding::vk_extension::vk_debug_utils::vk_flags::{VkDebugUtilsMessageSeverityFlagBitsEXT, VkDebugUtilsMessageTypeFlagBitsEXT};
use oxydoras_vulkan::binding::vk_name::VkName;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkCommandBufferLevel, VkDescriptorType, VkFormat, VkImageViewType, VkVertexInputRate};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_descriptor_set_layout_binding::VkDescriptorSetLayoutBinding;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_flags::{VkBufferUsageFlags, VkImageAspectFlags, VkImageUsageFlags, VkMemoryPropertyFlags, VkShaderStageFlags};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_image_view_create_info::VkImageSubresourceRange;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_physical_device_features::VkPhysicalDeviceFeatures;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_pipeline_color_blend_attachment_state::VkPipelineColorBlendAttachmentState;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_pipeline_vertex_input_state_create_info::{VkVertexInputAttributeDescription, VkVertexInputBindingDescription};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::{VkBool32, VkDescriptorPoolSize, VkExtent2D, VkExtent3D};
use oxydoras_vulkan::binding::vk_vulkan_1_2::vk_physical_device_descriptor_indexing_features::VkPhysicalDeviceDescriptorIndexingFeatures;
use oxydoras_vulkan::binding::vk_vulkan_1_3::vk_physical_device_dynamic_rendering_features::VkPhysicalDeviceDynamicRenderingFeatures;
use oxydoras_vulkan::errors::vk_error::VkError;
use oxydoras_vulkan::wrappers::buffer::{RawBuffer, RawBufferDescription};
use oxydoras_vulkan::wrappers::command_pool::{RawCommandPool, RawCommandPoolDescription};
use oxydoras_vulkan::wrappers::debugger::{RawDebugger, RawDebuggerDescription};
use oxydoras_vulkan::wrappers::descriptor_pool::RawDescriptorPool;
use oxydoras_vulkan::wrappers::descriptor_set_layout::RawDescriptorSetLayout;
use oxydoras_vulkan::wrappers::device::{RawDevice, RawDeviceDescription};
use oxydoras_vulkan::wrappers::device_memory::{RawDeviceMemory, RawDeviceMemoryDescription};
use oxydoras_vulkan::wrappers::fence::RawFence;
use oxydoras_vulkan::wrappers::image::{RawImage, RawImageDescription};
use oxydoras_vulkan::wrappers::image_view::{RawImageView, RawImageViewDescription};
use oxydoras_vulkan::wrappers::instance::{RawInstance, RawInstanceDescription};
use oxydoras_vulkan::wrappers::physical_device::RawPhysicalDevice;
use oxydoras_vulkan::wrappers::pipeline::{RawPipeline, RawPipelineDescription};
use oxydoras_vulkan::wrappers::pipeline_layout::{RawPipelineLayout, RawPipelineLayoutDescription};
use oxydoras_vulkan::wrappers::sampler::RawSampler;
use oxydoras_vulkan::wrappers::semaphore::RawSemaphore;
use oxydoras_vulkan::wrappers::shader_module::{RawShaderModuleDescription, RawShaderModule};

const VERTEX_SHADER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/shaders/triangle.vert.spv");
const FRAGMENT_SHADER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/shaders/triangle.frag.spv");

/// Les fautes signalées par les validation layers. `static` car `RawDebuggerDescription` ne transmet pas de données au
/// callback.
static MESSAGES: Mutex<Vec<String>> = Mutex::new(Vec::new());

unsafe extern "system" fn recevoir(severite: VkDebugUtilsMessageSeverityFlagBitsEXT, _: VkDebugUtilsMessageTypeFlagBitsEXT, donnees: *const VkDebugUtilsMessengerCallbackDataEXT, _: *mut std::ffi::c_void) -> VkBool32 {
    let fautes = VkDebugUtilsMessageSeverityFlagBitsEXT::VK_DEBUG_UTILS_MESSAGE_SEVERITY_WARNING_BIT_EXT | VkDebugUtilsMessageSeverityFlagBitsEXT::VK_DEBUG_UTILS_MESSAGE_SEVERITY_ERROR_BIT_EXT;
    if fautes.contains(severite) {
        // SAFETY: Vulkan donne des pointeurs valides pendant l'appel.
        let message = unsafe { CStr::from_ptr((*donnees).p_message) };

        // Pas de `unwrap` : une panique ne doit pas traverser le code C qui nous appelle.
        if let Ok(mut messages) = MESSAGES.lock() {
            messages.push(message.to_string_lossy().into_owned());
        }
    }
    VkBool32::VK_FALSE
}

struct Moteur {
    instance: Arc<RawInstance>,
    debugger: RawDebugger,
    physical_device: RawPhysicalDevice,
    device: Arc<RawDevice>,
    famille: u32,
}

impl Moteur {
    fn new() -> Result<Self, VkError> {
        let vulkan = charger_vulkan();
        let description = RawInstanceDescription {
            enabled_extension: vec![VkName::new(EXT_DEBUG_UTILS_NAME)],
            enabled_layers: vec![VkName::new(LAYER_KHRONOS_VALIDATION_NAME)],
            application_name: c"tests des wrappers",
            application_version: 1,
            engine_name: c"oxydoras",
            engine_version: 1,
            api_version: VK_VERSION_1_3,
        };
        let instance = Arc::new(RawInstance::new(&vulkan, &description)?);

        // L'instance, puis le device, gardent leur propre `VkVulkan`, avec les fonctions de leurs extensions.
        let vulkan = instance.vulkan();
        let debugger = RawDebugger::new(vulkan, &instance, RawDebuggerDescription { callback: Some(recevoir) })?;

        let handle = *instance.enumerate_physical_devices(vulkan)?.first().expect("aucun pilote Vulkan trouvé");
        let physical_device = RawPhysicalDevice::from_handle(vulkan, handle)?;
        let famille = physical_device.queue_families().iter().position(|famille| famille.properties.queue_flags.is_graphics()).expect("aucune queue graphique") as u32;

        let features = VkPhysicalDeviceFeatures::default();

        // `RawDescriptorSetLayout::bindless` a besoin de ces options.
        let bindless = VkPhysicalDeviceDescriptorIndexingFeatures::default()
            .runtime_descriptor_array(VkBool32::VK_TRUE)
            .descriptor_binding_partially_bound(VkBool32::VK_TRUE)
            .descriptor_binding_sampled_image_update_after_bind(VkBool32::VK_TRUE)
            .descriptor_binding_storage_buffer_update_after_bind(VkBool32::VK_TRUE)
            .shader_sampled_image_array_non_uniform_indexing(VkBool32::VK_TRUE)
            .descriptor_binding_variable_descriptor_count(VkBool32::VK_TRUE);
        let description = RawDeviceDescription {
            enabled_extensions: &[],
            enabled_features: &features,
            descriptor_indexing_features: bindless,
            dynamic_rendering_features: VkPhysicalDeviceDynamicRenderingFeatures::enabled(),
            graphic_queue_indice: famille,
            transfer_queue_indice: famille,
            compute_queue_indice: famille,
            present_queue_indice: famille,
        };
        let device = Arc::new(RawDevice::new(&instance, &physical_device, description)?);

        Ok(Self { instance, debugger, physical_device, device, famille })
    }

    /// Détruit le device et l'instance, puis échoue si les validation layers ont signalé quelque chose.
    fn detruire(self) -> Result<(), VkError> {
        drop(self.device);
        self.debugger.destroy(self.instance.vulkan(), &self.instance)?;
        drop(self.instance);

        let messages = MESSAGES.lock().unwrap();
        assert!(messages.is_empty(), "les validation layers signalent :\n{}", messages.join("\n"));
        Ok(())
    }
}

#[test]
fn cree_un_pipeline() -> Result<(), VkError> {
    let moteur = Moteur::new()?;
    let (vulkan, device) = (moteur.device.vulkan(), &moteur.device);

    let shaders = [
        RawShaderModule::new(vulkan, device, RawShaderModuleDescription { source_path: VERTEX_SHADER, stage: VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT })?,
        RawShaderModule::new(vulkan, device, RawShaderModuleDescription { source_path: FRAGMENT_SHADER, stage: VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT })?,
    ];
    let layout = RawPipelineLayout::new(vulkan, device, &RawPipelineLayoutDescription { set_layouts: &[], push_constant_ranges: &[] })?;

    // Un sommet : une position (2 `f32`) puis une couleur (3 `f32`), comme dans `shaders/triangle.vert`.
    let bindings = [VkVertexInputBindingDescription { binding: 0, stride: 20, input_rate: VkVertexInputRate::VK_VERTEX_INPUT_RATE_VERTEX }];
    let attributs = [VkVertexInputAttributeDescription::new(0, 0, VkFormat::VK_FORMAT_R32G32_SFLOAT, 0), VkVertexInputAttributeDescription::new(0, 1, VkFormat::VK_FORMAT_R32G32B32_SFLOAT, 8)];
    let description = RawPipelineDescription {
        extent: VkExtent2D::new(64, 64),
        shader_modules: &shaders,
        vertex_input_binding_description: &bindings,
        vertex_input_attribute_description: &attributs,
        color_blend_attachment_states: &[VkPipelineColorBlendAttachmentState::default()],
        rendering_color_attachment_formats: &[VkFormat::VK_FORMAT_R8G8B8A8_UNORM],
        ..Default::default()
    };
    let pipeline = RawPipeline::new(vulkan, device, &layout, &description)?;
    assert!(!pipeline.handle().is_null());

    pipeline.destroy(vulkan, device);
    layout.destroy(vulkan, device);
    shaders.iter().for_each(|shader| shader.destroy(vulkan, device));
    moteur.detruire()
}

#[test]
fn cree_les_autres_objets() -> Result<(), VkError> {
    let moteur = Moteur::new()?;
    let (vulkan, device) = (moteur.device.vulkan(), &moteur.device);

    let mut buffer = RawBuffer::new(device, &RawBufferDescription::new(16, VkBufferUsageFlags::VK_BUFFER_USAGE_VERTEX_BUFFER_BIT, VkMemoryPropertyFlags::VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT))?;
    let besoins = buffer.memory_requirements();
    let memory_type_index = moteur.physical_device.find_memory_type(besoins.memory_type_bits, VkMemoryPropertyFlags::VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT)?;
    let memoire = Arc::new(RawDeviceMemory::new(device, &RawDeviceMemoryDescription { size: besoins.size, memory_type_index })?);
    buffer.bind(&memoire)?;
    assert!(matches!(buffer.bind(&memoire), Err(VkError::BufferAlreadyBound)));

    let description = RawImageDescription {
        format: VkFormat::VK_FORMAT_R8G8B8A8_UNORM,
        extent: VkExtent3D::from(VkExtent2D::new(4, 4)),
        usage: VkImageUsageFlags::VK_IMAGE_USAGE_SAMPLED_BIT,
        memory_properties: VkMemoryPropertyFlags::VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT,
        ..Default::default()
    };
    let mut image = RawImage::new(device, &description)?;
    let besoins = image.memory_requirements();
    let memory_type_index = moteur.physical_device.find_memory_type(besoins.memory_type_bits, VkMemoryPropertyFlags::VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT)?;
    let memoire_image = Arc::new(RawDeviceMemory::new(device, &RawDeviceMemoryDescription { size: besoins.size, memory_type_index })?);
    image.bind(&memoire_image)?;
    assert!(matches!(image.bind(&memoire_image), Err(VkError::ImageAlreadyBound)));

    let description = RawImageViewDescription {
        view_type: VkImageViewType::VK_IMAGE_VIEW_TYPE_2D,
        image_subresource_range: VkImageSubresourceRange {
            aspect_mask: VkImageAspectFlags::VK_IMAGE_ASPECT_COLOR_BIT,
            layer_count: 1,
            level_count: 1,
            ..Default::default()
        },
    };
    let view = RawImageView::new(&Arc::new(image), &description)?;
    let sampler = RawSampler::new(vulkan, device)?;

    let bindings = [VkDescriptorSetLayoutBinding::default().descriptor_type(VkDescriptorType::VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER).descriptor_count(1).stage_flags(VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT)];
    let layout = RawDescriptorSetLayout::new(vulkan, device, &bindings)?;
    let bindless = RawDescriptorSetLayout::bindless(vulkan, device, &bindings)?;
    assert!(layout.get_binding(0).is_some());

    let taille = VkDescriptorPoolSize { descriptor_type: VkDescriptorType::VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER, descriptor_count: 1 };
    let descriptor_pool = RawDescriptorPool::new(vulkan, device, 1, &[taille], true)?;

    let command_pool = RawCommandPool::new(vulkan, device, &RawCommandPoolDescription { queue_family_index: moteur.famille })?;
    let command_buffers = command_pool.allocate_command_buffers(vulkan, device, VkCommandBufferLevel::VK_COMMAND_BUFFER_LEVEL_PRIMARY, 2)?;
    assert_eq!(command_buffers.len(), 2);

    let semaphore = RawSemaphore::new(vulkan, device)?;
    let fence = RawFence::new(vulkan, device, true)?; // déjà signalée : l'attente se termine tout de suite
    fence.wait_for(vulkan, device, true, 0)?;
    fence.reset(vulkan, device)?;

    fence.destroy(vulkan, device);
    semaphore.destroy(vulkan, device);
    command_pool.destroy(vulkan, device);
    descriptor_pool.destroy(vulkan, device);
    bindless.destroy(vulkan, device);
    layout.destroy(vulkan, device);
    sampler.destroy(vulkan, device);
    drop(memoire_image);
    drop(view); // la dernière à garder l'image et sa mémoire
    drop(memoire);
    drop(buffer); // le dernier à garder sa mémoire
    moteur.detruire()
}

#[test]
fn refuse_un_shader_mal_forme() -> Result<(), VkError> {
    let moteur = Moteur::new()?;

    // Du texte, dont la taille n'est pas un multiple de 4 : ce n'est pas du SPIR-V.
    let chemin = std::env::temp_dir().join(format!("oxydoras-shader-{}.spv", std::process::id()));
    std::fs::write(&chemin, b"12345").expect("écriture du fichier");
    let description = RawShaderModuleDescription { source_path: chemin.to_str().unwrap(), stage: VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT };
    let resultat = RawShaderModule::new(moteur.device.vulkan(), &moteur.device, description);
    let _ = std::fs::remove_file(&chemin);

    assert!(matches!(resultat, Err(VkError::ShaderModuleFileError { .. })));
    moteur.detruire()
}
