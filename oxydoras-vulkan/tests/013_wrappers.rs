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
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkCompareOp, VkFilter, VkSamplerAddressMode, VkCommandBufferLevel, VkDescriptorType, VkFormat, VkImageViewType, VkVertexInputRate};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_command_buffer_begin_info::VkCommandBufferBeginInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_descriptor_set_layout_binding::VkDescriptorSetLayoutBinding;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_flags::{VkBufferUsageFlags, VkImageAspectFlags, VkImageUsageFlags, VkMemoryPropertyFlags, VkShaderStageFlags};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_image_view_create_info::VkImageSubresourceRange;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_physical_device_features::VkPhysicalDeviceFeatures;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_pipeline_color_blend_attachment_state::VkPipelineColorBlendAttachmentState;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_pipeline_vertex_input_state_create_info::{VkVertexInputAttributeDescription, VkVertexInputBindingDescription};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::{VkBool32, VkDescriptorPoolSize, VkExtent2D, VkExtent3D};
use oxydoras_vulkan::binding::vk_vulkan_1_2::vk_physical_device_descriptor_indexing_features::VkPhysicalDeviceDescriptorIndexingFeatures;
use oxydoras_vulkan::binding::vk_vulkan_1_3::vk_physical_device_dynamic_rendering_features::VkPhysicalDeviceDynamicRenderingFeatures;
use oxydoras_vulkan::binding::vk_vulkan_1_3::vk_physical_device_synchronization_2_features::VkPhysicalDeviceSynchronization2Features;
use oxydoras_vulkan::binding::vk_vulkan_1_2::vk_flags::VkDescriptorBindingFlags;
use oxydoras_vulkan::errors::vk_error::VkError;
use oxydoras_vulkan::toolkit::context::physical_device::PhysicalDevice;
use oxydoras_vulkan::wrappers::buffer::{RawBuffer, RawBufferDescription};
use oxydoras_vulkan::wrappers::command_pool::{RawCommandPool, RawCommandPoolDescription};
use oxydoras_vulkan::wrappers::debugger::{RawDebugger, RawDebuggerDescription};
use oxydoras_vulkan::wrappers::descriptor_pool::{RawDescriptorPool, RawDescriptorPoolDescription};
use oxydoras_vulkan::wrappers::descriptor_set_layout::{RawDescriptorSetLayout, RawDescriptorSetLayoutDescription};
use oxydoras_vulkan::wrappers::device::{RawDevice, RawDeviceDescription};
use oxydoras_vulkan::wrappers::device_memory::{RawDeviceMemory, RawDeviceMemoryDescription};
use oxydoras_vulkan::wrappers::fence::{RawFence, RawFenceDescription};
use oxydoras_vulkan::wrappers::image::{RawImage, RawImageDescription};
use oxydoras_vulkan::wrappers::image_view::{RawImageView, RawImageViewDescription};
use oxydoras_vulkan::wrappers::instance::{RawInstance, RawInstanceDescription};
use oxydoras_vulkan::wrappers::pipeline::{RawPipeline, RawPipelineDescription};
use oxydoras_vulkan::wrappers::pipeline_layout::{RawPipelineLayout, RawPipelineLayoutDescription};
use oxydoras_vulkan::wrappers::queue::RawQueue;
use oxydoras_vulkan::wrappers::sampler::{RawSampler, RawSamplerDescription};
use oxydoras_vulkan::wrappers::semaphore::RawSemaphore;
use oxydoras_vulkan::wrappers::shader_module::{RawShaderModule, RawShaderModuleDescription};

const VERTEX_SHADER: &[u8] = include_bytes!("shaders/triangle.vert.spv");
const FRAGMENT_SHADER: &[u8] = include_bytes!("shaders/triangle.frag.spv");

/// Le SPIR-V en mots de 32 bits, comme Vulkan l'attend. `ShaderModule` de toolkit le fait à partir d'un fichier.
fn mots(spirv: &[u8]) -> Vec<u32> {
    spirv.as_chunks::<4>().0.iter().map(|mot| u32::from_ne_bytes(*mot)).collect()
}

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
    /// Celui de toolkit, qui sait choisir un type de mémoire.
    physical_device: PhysicalDevice,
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
            debugger: None,
        };
        let instance = Arc::new(RawInstance::new(&vulkan, &description)?);

        // SAFETY: `recevoir` lit les paramètres pendant l'appel seulement, et n'appelle pas Vulkan.
        let debugger = RawDebugger::new(&instance, &unsafe { RawDebuggerDescription::new(recevoir) })?;

        let physical_device = PhysicalDevice::enumerate(&instance)?.into_iter().next().expect("aucun pilote Vulkan trouvé");
        let famille = physical_device.raw_physical_device().queue_families().iter().position(|famille| famille.properties.queue_flags.is_graphics()).expect("aucune queue graphique") as u32;

        let features = VkPhysicalDeviceFeatures::default();

        // Les flags donnés à `RawDescriptorSetLayout` ont besoin de ces options.
        let bindless = VkPhysicalDeviceDescriptorIndexingFeatures::default()
            .runtime_descriptor_array(VkBool32::VK_TRUE)
            .descriptor_binding_partially_bound(VkBool32::VK_TRUE)
            .descriptor_binding_sampled_image_update_after_bind(VkBool32::VK_TRUE)
            .descriptor_binding_storage_buffer_update_after_bind(VkBool32::VK_TRUE)
            .shader_sampled_image_array_non_uniform_indexing(VkBool32::VK_TRUE);
        let description = RawDeviceDescription {
            enabled_extensions: &[],
            enabled_features: &features,
            descriptor_indexing_features: bindless,
            dynamic_rendering_features: VkPhysicalDeviceDynamicRenderingFeatures::enabled(),
            synchronization2_features: VkPhysicalDeviceSynchronization2Features::default(),
            graphic_queue_family: famille,
            transfer_queue_family: famille,
            compute_queue_family: famille,
            present_queue_family: famille,
        };
        let device = Arc::new(RawDevice::new(physical_device.raw_physical_device(), description)?);

        Ok(Self { instance, debugger, physical_device, device, famille })
    }

    /// Détruit le device et l'instance, puis échoue si les validation layers ont signalé quelque chose.
    fn detruire(self) -> Result<(), VkError> {
        drop(self.device);
        drop(self.physical_device); // garde aussi l'instance en vie
        drop(self.debugger);
        drop(self.instance);

        let messages = MESSAGES.lock().unwrap();
        assert!(messages.is_empty(), "les validation layers signalent :\n{}", messages.join("\n"));
        Ok(())
    }
}

#[test]
fn cree_un_pipeline() -> Result<(), VkError> {
    let moteur = Moteur::new()?;
    let device = &moteur.device;

    let shaders = [
        RawShaderModule::new(device, &RawShaderModuleDescription { stage: VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT, source: &mots(VERTEX_SHADER) })?,
        RawShaderModule::new(device, &RawShaderModuleDescription { stage: VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT, source: &mots(FRAGMENT_SHADER) })?,
    ];
    let layout = RawPipelineLayout::new(device, &RawPipelineLayoutDescription { set_layouts: &[], push_constant_ranges: &[] })?;

    // Un sommet : une position (2 `f32`) puis une couleur (3 `f32`), comme dans `shaders/triangle.vert`.
    let bindings = [VkVertexInputBindingDescription { binding: 0, stride: 20, input_rate: VkVertexInputRate::VK_VERTEX_INPUT_RATE_VERTEX }];
    let attributs = [VkVertexInputAttributeDescription::new(0, 0, VkFormat::VK_FORMAT_R32G32_SFLOAT, 0), VkVertexInputAttributeDescription::new(0, 1, VkFormat::VK_FORMAT_R32G32B32_SFLOAT, 8)];
    let description = RawPipelineDescription {
        extent: VkExtent2D::new(64, 64),
        shader_modules: &[&shaders[0], &shaders[1]],
        vertex_input_binding_description: &bindings,
        vertex_input_attribute_description: &attributs,
        color_blend_attachment_states: &[VkPipelineColorBlendAttachmentState::default()],
        rendering_color_attachment_formats: &[VkFormat::VK_FORMAT_R8G8B8A8_UNORM],
        ..Default::default()
    };
    let pipeline = RawPipeline::new(device, &layout, &description)?;
    assert!(pipeline.to_string().starts_with("RawPipeline[@"), "{pipeline}");

    drop(pipeline);
    drop(layout);
    drop(shaders);
    moteur.detruire()
}

#[test]
fn cree_les_autres_objets() -> Result<(), VkError> {
    let moteur = Moteur::new()?;
    let device = &moteur.device;

    let mut buffer = RawBuffer::new(device, &RawBufferDescription::new(16, VkBufferUsageFlags::VK_BUFFER_USAGE_VERTEX_BUFFER_BIT, VkMemoryPropertyFlags::VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT))?;
    let besoins = buffer.memory_requirements();
    let memory_type_index = moteur.physical_device.find_memory_type(besoins.memory_type_bits, VkMemoryPropertyFlags::VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT)?;
    let memoire = Arc::new(RawDeviceMemory::new(device, &RawDeviceMemoryDescription { size: besoins.size, memory_type_index })?);
    // Trop loin pour cette mémoire : refusé avant d'appeler Vulkan.
    assert!(matches!(buffer.bind(&memoire, memoire.size()), Err(VkError::MemoryInvalidOffset { .. })));
    buffer.bind(&memoire, 0)?;
    assert!(matches!(buffer.bind(&memoire, 0), Err(VkError::BufferAlreadyBound)));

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
    image.bind(&memoire_image, 0)?;
    assert!(matches!(image.bind(&memoire_image, 0), Err(VkError::ImageAlreadyBound)));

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
    let sampler = RawSampler::new(device, &RawSamplerDescription::default())?;

    // Une texture sans répétition ni flou, et un sampler pour lire une ombre.
    let bord = VkSamplerAddressMode::VK_SAMPLER_ADDRESS_MODE_CLAMP_TO_EDGE;
    let description = RawSamplerDescription { mag_filter: VkFilter::VK_FILTER_NEAREST, address_mode_u: bord, address_mode_v: bord, ..Default::default() };
    let pixels = RawSampler::new(device, &description)?;
    let ombre = RawSampler::new(device, &RawSamplerDescription { compare_op: Some(VkCompareOp::VK_COMPARE_OP_LESS), ..Default::default() })?;

    let bindings = [VkDescriptorSetLayoutBinding::default().descriptor_type(VkDescriptorType::VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER).descriptor_count(1).stage_flags(VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT)];
    let layout = RawDescriptorSetLayout::new(device, &RawDescriptorSetLayoutDescription { bindings: &bindings, ..Default::default() })?;
    let bindless = RawDescriptorSetLayout::new(device, &RawDescriptorSetLayoutDescription { bindings: &bindings, binding_flags: &[VkDescriptorBindingFlags::VK_DESCRIPTOR_BINDING_UPDATE_AFTER_BIND_BIT] })?;
    assert!(layout.get_binding(0).is_some());

    // Deux flags pour un seul binding : refusé avant d'appeler Vulkan.
    let flags = [VkDescriptorBindingFlags::VK_DESCRIPTOR_BINDING_PARTIALLY_BOUND_BIT; 2];
    let resultat = RawDescriptorSetLayout::new(device, &RawDescriptorSetLayoutDescription { bindings: &bindings, binding_flags: &flags });
    assert!(matches!(resultat, Err(VkError::DescriptorSetLayoutFlagsMismatch { binding_count: 1, flags_count: 2 })));
    let pipeline_layout = RawPipelineLayout::new(device, &RawPipelineLayoutDescription { set_layouts: &[&layout, &bindless], push_constant_ranges: &[] })?;

    let taille = VkDescriptorPoolSize { descriptor_type: VkDescriptorType::VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER, descriptor_count: 1 };
    let descriptor_pool = RawDescriptorPool::new(device, &RawDescriptorPoolDescription { max_sets: 1, pool_sizes: &[taille], update_after_bind: true })?;

    let command_pool = Arc::new(RawCommandPool::new(device, &RawCommandPoolDescription { queue_family_index: moteur.famille })?);
    let command_buffers = command_pool.allocate_command_buffers(VkCommandBufferLevel::VK_COMMAND_BUFFER_LEVEL_PRIMARY, 2)?;
    assert_eq!(command_buffers.len(), 2);
    assert!(command_pool.allocate_command_buffers(VkCommandBufferLevel::VK_COMMAND_BUFFER_LEVEL_PRIMARY, 0)?.is_empty());

    // Chaque command buffer garde son pool en vie : on peut encore l'enregistrer après avoir lâché le pool.
    drop(command_pool);
    let commandes = command_buffers[0].handle();
    // SAFETY: le command buffer est neuf, et valide tant que `command_buffers` existe.
    unsafe {
        device.vulkan().v1_0().vk_begin_command_buffer(&commandes, &VkCommandBufferBeginInfo::default()).into_result()?;
        device.vulkan().v1_0().vk_end_command_buffer(&commandes).into_result()?;
    }

    // Le device n'a créé une queue que pour `famille`.
    RawQueue::new(device, moteur.famille)?.wait_idle()?;
    let inconnue = moteur.famille + 1;
    assert!(matches!(RawQueue::new(device, inconnue), Err(VkError::DeviceQueueFamilyNotRequested { family }) if family == inconnue));

    let semaphore = RawSemaphore::new(device)?;
    let fence = RawFence::new(device, &RawFenceDescription { signaled: true })?; // déjà signalée : l'attente se termine tout de suite
    assert!(fence.wait_for(0)?);
    fence.reset()?;
    assert!(!fence.wait_for(0)?); // plus signalée : ce n'est pas une erreur

    drop(fence);
    drop(semaphore);
    drop(command_buffers); // les derniers à garder le pool
    drop(descriptor_pool);
    drop(pipeline_layout);
    drop(bindless);
    drop(layout);
    drop(ombre);
    drop(pixels);
    drop(sampler);
    drop(memoire_image);
    drop(view); // la dernière à garder l'image et sa mémoire
    drop(memoire);
    drop(buffer); // le dernier à garder sa mémoire
    moteur.detruire()
}
