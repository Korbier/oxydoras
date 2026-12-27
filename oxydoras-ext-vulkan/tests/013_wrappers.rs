//! Exemple : créer les objets de Vulkan avec les wrappers, de l'instance au pipeline.
//!
//! `006_triangle.rs` fait la même chose avec le binding seul.

mod common;

use std::ffi::CStr;
use std::sync::{Arc, Mutex};

use common::load_vulkan;
use oxydoras_ext_vulkan::binding::constants::extensions::extension::EXT_DEBUG_UTILS_NAME;
use oxydoras_ext_vulkan::binding::constants::layers::LAYER_KHRONOS_VALIDATION_NAME;
use oxydoras_ext_vulkan::binding::constants::versions::VK_VERSION_1_3;
use oxydoras_ext_vulkan::binding::vk_extension::vk_debug_utils::vk_debug_utils_messenger_create_info_ext::VkDebugUtilsMessengerCallbackDataEXT;
use oxydoras_ext_vulkan::binding::vk_extension::vk_debug_utils::vk_flags::{VkDebugUtilsMessageSeverityFlagBitsEXT, VkDebugUtilsMessageTypeFlagBitsEXT};
use oxydoras_ext_vulkan::binding::vk_name::VkName;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkCompareOp, VkFilter, VkSamplerAddressMode, VkCommandBufferLevel, VkDescriptorType, VkFormat, VkImageViewType, VkVertexInputRate};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_command_buffer_begin_info::VkCommandBufferBeginInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_descriptor_set_layout_binding::VkDescriptorSetLayoutBinding;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_flags::{VkBufferUsageFlags, VkImageAspectFlags, VkImageUsageFlags, VkMemoryPropertyFlags, VkShaderStageFlags};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_image_view_create_info::VkImageSubresourceRange;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_physical_device_features::VkPhysicalDeviceFeatures;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_pipeline_color_blend_attachment_state::VkPipelineColorBlendAttachmentState;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_pipeline_vertex_input_state_create_info::{VkVertexInputAttributeDescription, VkVertexInputBindingDescription};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_types::{VkBool32, VkDescriptorPoolSize, VkExtent2D, VkExtent3D};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_2::vk_physical_device_descriptor_indexing_features::VkPhysicalDeviceDescriptorIndexingFeatures;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_3::vk_physical_device_dynamic_rendering_features::VkPhysicalDeviceDynamicRenderingFeatures;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_3::vk_physical_device_synchronization_2_features::VkPhysicalDeviceSynchronization2Features;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_2::vk_flags::VkDescriptorBindingFlags;
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::wrappers::{
    RawBuffer, RawBufferDescription, RawCommandPool, RawCommandPoolDescription, RawDebugger, RawDebuggerDescription, RawDescriptorPool, RawDescriptorPoolDescription, RawDescriptorSetLayout, RawDescriptorSetLayoutDescription, RawDevice,
    RawDeviceDescription, RawDeviceMemory, RawDeviceMemoryDescription, RawFence, RawFenceDescription, RawImage, RawImageDescription, RawImageView, RawImageViewDescription, RawInstance, RawPhysicalDevice, RawInstanceDescription,
    RawPipeline, RawPipelineDescription, RawPipelineLayout, RawPipelineLayoutDescription, RawQueue, RawSampler, RawSamplerDescription, RawSemaphore, RawShaderModule, RawShaderModuleDescription,
};

const VERTEX_SHADER: &[u8] = include_bytes!("shaders/triangle.vert.spv");
const FRAGMENT_SHADER: &[u8] = include_bytes!("shaders/triangle.frag.spv");

/// Le SPIR-V en mots de 32 bits, comme Vulkan l'attend. `ShaderModule` de toolkit le fait à partir d'un fichier.
fn words(spirv: &[u8]) -> Vec<u32> {
    spirv.as_chunks::<4>().0.iter().map(|word| u32::from_ne_bytes(*word)).collect()
}

/// Les fautes signalées par les validation layers. `static` car `RawDebuggerDescription` ne transmet pas de données au
/// callback.
static MESSAGES: Mutex<Vec<String>> = Mutex::new(Vec::new());

unsafe extern "system" fn receive(severity: VkDebugUtilsMessageSeverityFlagBitsEXT, _: VkDebugUtilsMessageTypeFlagBitsEXT, data: *const VkDebugUtilsMessengerCallbackDataEXT, _: *mut std::ffi::c_void) -> VkBool32 {
    let faults = VkDebugUtilsMessageSeverityFlagBitsEXT::VK_DEBUG_UTILS_MESSAGE_SEVERITY_WARNING_BIT_EXT | VkDebugUtilsMessageSeverityFlagBitsEXT::VK_DEBUG_UTILS_MESSAGE_SEVERITY_ERROR_BIT_EXT;
    if faults.contains(severity) {
        // SAFETY: Vulkan donne des pointeurs valides pendant l'appel.
        let message = unsafe { CStr::from_ptr((*data).p_message) };

        // Pas de `unwrap` : une panique ne doit pas traverser le code C qui nous appelle.
        if let Ok(mut messages) = MESSAGES.lock() {
            messages.push(message.to_string_lossy().into_owned());
        }
    }
    VkBool32::VK_FALSE
}

struct Engine {
    instance: Arc<RawInstance>,
    debugger: RawDebugger,
    physical_device: RawPhysicalDevice,
    device: Arc<RawDevice>,
    family: u32,
}

impl Engine {
    fn new() -> Result<Self, VkError> {
        let vulkan = load_vulkan();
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

        // SAFETY: `receive` lit les paramètres pendant l'appel seulement, et n'appelle pas Vulkan.
        let debugger = RawDebugger::new(&instance, &unsafe { RawDebuggerDescription::new(receive) })?;

        let physical_device = RawPhysicalDevice::enumerate(&instance)?.into_iter().next().expect("aucun pilote Vulkan trouvé");
        let family = physical_device.queue_families().iter().position(|family| family.properties.queue_flags.is_graphics()).expect("aucune queue graphique") as u32;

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
            queue_families: &[family],
        };
        let device = Arc::new(RawDevice::new(&physical_device, description)?);

        Ok(Self { instance, debugger, physical_device, device, family })
    }

    /// Le premier type de mémoire que la ressource accepte (`type_filter`) et qui possède `properties`. `PhysicalDevice` de toolkit
    /// le fait aussi.
    fn find_memory_type(&self, type_filter: u32, properties: VkMemoryPropertyFlags) -> Result<u32, VkError> {
        let memory = self.physical_device.memory_properties();
        let suits = |index: &u32| type_filter & (1 << index) != 0 && memory.memory_types[*index as usize].property_flags.contains(properties);
        (0..memory.memory_type_count).find(suits).ok_or(VkError::DeviceNoSuitableMemoryType { type_filter, properties })
    }

    /// Détruit le device et l'instance, puis échoue si les validation layers ont signalé quelque chose.
    fn destroy(self) -> Result<(), VkError> {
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
fn creates_a_pipeline() -> Result<(), VkError> {
    let engine = Engine::new()?;
    let device = &engine.device;

    let shaders = [
        RawShaderModule::new(device, &RawShaderModuleDescription { stage: VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT, source: &words(VERTEX_SHADER) })?,
        RawShaderModule::new(device, &RawShaderModuleDescription { stage: VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT, source: &words(FRAGMENT_SHADER) })?,
    ];
    let layout = RawPipelineLayout::new(device, &RawPipelineLayoutDescription { set_layouts: &[], push_constant_ranges: &[] })?;

    // Un sommet : une position (2 `f32`) puis une couleur (3 `f32`), comme dans `shaders/triangle.vert`.
    let bindings = [VkVertexInputBindingDescription { binding: 0, stride: 20, input_rate: VkVertexInputRate::VK_VERTEX_INPUT_RATE_VERTEX }];
    let attributes = [VkVertexInputAttributeDescription::new(0, 0, VkFormat::VK_FORMAT_R32G32_SFLOAT, 0), VkVertexInputAttributeDescription::new(0, 1, VkFormat::VK_FORMAT_R32G32B32_SFLOAT, 8)];
    let description = RawPipelineDescription {
        extent: VkExtent2D::new(64, 64),
        shader_modules: &[&shaders[0], &shaders[1]],
        vertex_input_binding_description: &bindings,
        vertex_input_attribute_description: &attributes,
        color_blend_attachment_states: &[VkPipelineColorBlendAttachmentState::default()],
        rendering_color_attachment_formats: &[VkFormat::VK_FORMAT_R8G8B8A8_UNORM],
        ..Default::default()
    };
    let pipeline = RawPipeline::new(device, &layout, &description)?;
    assert!(pipeline.to_string().starts_with("RawPipeline[@"), "{pipeline}");

    drop(pipeline);
    drop(layout);
    drop(shaders);
    engine.destroy()
}

#[test]
fn creates_the_other_objects() -> Result<(), VkError> {
    let engine = Engine::new()?;
    let device = &engine.device;

    let mut buffer = RawBuffer::new(device, &RawBufferDescription::new(16, VkBufferUsageFlags::VK_BUFFER_USAGE_VERTEX_BUFFER_BIT))?;
    let requirements = buffer.memory_requirements();
    let memory_type_index = engine.find_memory_type(requirements.memory_type_bits, VkMemoryPropertyFlags::VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT)?;
    let memory = Arc::new(RawDeviceMemory::new(device, &RawDeviceMemoryDescription { size: requirements.size, memory_type_index })?);
    // Trop loin pour cette mémoire : refusé avant d'appeler Vulkan.
    assert!(matches!(buffer.bind(&memory, memory.size()), Err(VkError::MemoryInvalidOffset { .. })));
    buffer.bind(&memory, 0)?;
    assert!(matches!(buffer.bind(&memory, 0), Err(VkError::BufferAlreadyBound)));

    let description = RawImageDescription {
        format: VkFormat::VK_FORMAT_R8G8B8A8_UNORM,
        extent: VkExtent3D::from(VkExtent2D::new(4, 4)),
        usage: VkImageUsageFlags::VK_IMAGE_USAGE_SAMPLED_BIT,
        ..Default::default()
    };
    let mut image = RawImage::new(device, &description)?;
    let requirements = image.memory_requirements();
    let memory_type_index = engine.find_memory_type(requirements.memory_type_bits, VkMemoryPropertyFlags::VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT)?;
    let image_memory = Arc::new(RawDeviceMemory::new(device, &RawDeviceMemoryDescription { size: requirements.size, memory_type_index })?);
    image.bind(&image_memory, 0)?;
    assert!(matches!(image.bind(&image_memory, 0), Err(VkError::ImageAlreadyBound)));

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
    let edge = VkSamplerAddressMode::VK_SAMPLER_ADDRESS_MODE_CLAMP_TO_EDGE;
    let description = RawSamplerDescription { mag_filter: VkFilter::VK_FILTER_NEAREST, address_mode_u: edge, address_mode_v: edge, ..Default::default() };
    let pixels = RawSampler::new(device, &description)?;
    let shadow = RawSampler::new(device, &RawSamplerDescription { compare_op: Some(VkCompareOp::VK_COMPARE_OP_LESS), ..Default::default() })?;

    let bindings = [VkDescriptorSetLayoutBinding::default().descriptor_type(VkDescriptorType::VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER).descriptor_count(1).stage_flags(VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT)];
    let layout = RawDescriptorSetLayout::new(device, &RawDescriptorSetLayoutDescription { bindings: &bindings, ..Default::default() })?;
    let bindless = RawDescriptorSetLayout::new(device, &RawDescriptorSetLayoutDescription { bindings: &bindings, binding_flags: &[VkDescriptorBindingFlags::VK_DESCRIPTOR_BINDING_UPDATE_AFTER_BIND_BIT] })?;
    assert!(layout.get_binding(0).is_some());

    // Deux flags pour un seul binding : refusé avant d'appeler Vulkan.
    let flags = [VkDescriptorBindingFlags::VK_DESCRIPTOR_BINDING_PARTIALLY_BOUND_BIT; 2];
    let result = RawDescriptorSetLayout::new(device, &RawDescriptorSetLayoutDescription { bindings: &bindings, binding_flags: &flags });
    assert!(matches!(result, Err(VkError::DescriptorSetLayoutFlagsMismatch { binding_count: 1, flags_count: 2 })));
    let pipeline_layout = RawPipelineLayout::new(device, &RawPipelineLayoutDescription { set_layouts: &[&layout, &bindless], push_constant_ranges: &[] })?;

    let size = VkDescriptorPoolSize { descriptor_type: VkDescriptorType::VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER, descriptor_count: 1 };
    let descriptor_pool = RawDescriptorPool::new(device, &RawDescriptorPoolDescription { max_sets: 1, pool_sizes: &[size], update_after_bind: true })?;

    let command_pool = Arc::new(RawCommandPool::new(device, &RawCommandPoolDescription { queue_family_index: engine.family })?);
    let command_buffers = command_pool.allocate_command_buffers(VkCommandBufferLevel::VK_COMMAND_BUFFER_LEVEL_PRIMARY, 2)?;
    assert_eq!(command_buffers.len(), 2);
    assert!(command_pool.allocate_command_buffers(VkCommandBufferLevel::VK_COMMAND_BUFFER_LEVEL_PRIMARY, 0)?.is_empty());

    // Chaque command buffer garde son pool en vie : on peut encore l'enregistrer après avoir lâché le pool.
    drop(command_pool);
    let commands = command_buffers[0].handle();
    // SAFETY: le command buffer est neuf, et valide tant que `command_buffers` existe.
    unsafe {
        device.vulkan().v1_0().vk_begin_command_buffer(&commands, &VkCommandBufferBeginInfo::default()).into_result()?;
        device.vulkan().v1_0().vk_end_command_buffer(&commands).into_result()?;
    }

    // Le device n'a créé une queue que pour `family`.
    RawQueue::new(device, engine.family)?.wait_idle()?;
    let unknown = engine.family + 1;
    assert!(matches!(RawQueue::new(device, unknown), Err(VkError::DeviceQueueFamilyNotRequested { family }) if family == unknown));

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
    drop(shadow);
    drop(pixels);
    drop(sampler);
    drop(image_memory);
    drop(view); // la dernière à garder l'image et sa mémoire
    drop(memory);
    drop(buffer); // le dernier à garder sa mémoire
    engine.destroy()
}
