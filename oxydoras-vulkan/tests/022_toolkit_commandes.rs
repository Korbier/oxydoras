//! Exemple : dessiner le triangle de `017_wrappers_triangle.rs` avec le `CommandPool` et le `CommandBuffer` de toolkit.
//!
//! L'enregistrement et l'envoi des commandes ne passent plus par le binding. Les sommets sont copiés dans la mémoire du GPU, et
//! chaque image retient sa disposition : `transition_image_layout` n'a besoin que de la suivante.

mod commun;

use std::ffi::CStr;
use std::sync::{Arc, Mutex};

use commun::{charger_vulkan, copier_image_vers_buffer};
use oxydoras_vulkan::binding::constants::extensions::extension::EXT_DEBUG_UTILS_NAME;
use oxydoras_vulkan::binding::constants::layers::LAYER_KHRONOS_VALIDATION_NAME;
use oxydoras_vulkan::binding::constants::versions::VK_VERSION_1_3;
use oxydoras_vulkan::binding::vk_extension::vk_debug_utils::vk_debug_utils_messenger_create_info_ext::VkDebugUtilsMessengerCallbackDataEXT;
use oxydoras_vulkan::binding::vk_extension::vk_debug_utils::vk_flags::{VkDebugUtilsMessageSeverityFlagBitsEXT, VkDebugUtilsMessageTypeFlagBitsEXT};
use oxydoras_vulkan::binding::vk_name::VkName;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_buffer_memory_barrier::VkBufferMemoryBarrier;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkCommandBufferLevel, VkDynamicState, VkFormat, VkImageLayout, VkIndexType, VkVertexInputRate};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_flags::{VkAccessFlags, VkBufferUsageFlags, VkCommandBufferUsageFlags, VkCullModeFlags, VkDependencyFlags, VkImageAspectFlags, VkImageUsageFlags, VkPipelineStageFlags, VkShaderStageFlags};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_pipeline_color_blend_attachment_state::VkPipelineColorBlendAttachmentState;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_pipeline_vertex_input_state_create_info::{VkVertexInputAttributeDescription, VkVertexInputBindingDescription};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::{VkBool32, VkBufferCopy, VkBufferImageCopy, VkExtent2D, VkExtent3D, VkImageSubresourceLayers};
use oxydoras_vulkan::binding::vk_vulkan_1_3::vk_rendering_attachment_info::VkRenderingAttachmentInfo;
use oxydoras_vulkan::errors::vk_error::VkError;
use oxydoras_vulkan::toolkit::buffer::Buffer;
use oxydoras_vulkan::toolkit::command::command_pool::{CommandPool, CommandPoolDescription};
use oxydoras_vulkan::toolkit::context::device::{Device, DeviceDescription};
use oxydoras_vulkan::toolkit::context::physical_device::PhysicalDevice;
use oxydoras_vulkan::toolkit::context::queue::SubmitDescription;
use oxydoras_vulkan::toolkit::image::Image;
use oxydoras_vulkan::toolkit::image_resource::ImageResource;
use oxydoras_vulkan::toolkit::shader_module::ShaderModule;
use oxydoras_vulkan::wrappers::{
    MemoryAccess, RawBufferDescription, RawDebugger, RawDebuggerDescription, RawFence, RawFenceDescription, RawImageDescription, RawInstance, RawInstanceDescription, RawPipeline, RawPipelineDescription, RawPipelineLayout,
    RawPipelineLayoutDescription,
};

const VERTEX_SHADER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/shaders/triangle.vert.spv");
const FRAGMENT_SHADER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/shaders/triangle.frag.spv");

/// Sans conversion sRGB : une couleur de 1.0 donne exactement 255.
const FORMAT: VkFormat = VkFormat::VK_FORMAT_R8G8B8A8_UNORM;
const COTE: u32 = 64;

/// Une position (x, y), puis une couleur (r, v, b), comme dans `shaders/triangle.vert`.
const SOMMETS: [[f32; 5]; 3] = [[-0.5, -0.5, 1.0, 0.2, 0.0], [0.5, -0.5, 1.0, 0.2, 0.0], [0.0, 0.5, 1.0, 0.2, 0.0]];
const INDICES: [u16; 3] = [0, 1, 2];
const FOND: [f32; 4] = [0.0, 0.0, 1.0, 1.0];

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
fn dessine_un_triangle_avec_le_command_buffer() -> Result<(), VkError> {
    let vulkan = charger_vulkan();
    let description = RawInstanceDescription {
        enabled_extension: vec![VkName::new(EXT_DEBUG_UTILS_NAME)],
        enabled_layers: vec![VkName::new(LAYER_KHRONOS_VALIDATION_NAME)],
        application_name: c"triangle avec le command buffer",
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
    let description = DeviceDescription {
        graphic_queue_family: famille,
        transfer_queue_family: famille,
        compute_queue_family: famille,
        present_queue_family: famille,
        use_dynamic_rendering: true,
        ..Default::default()
    };
    let device = Device::new(physical_device, &description)?;

    let pixels = dessiner(&instance, &device, famille)?;

    // Tout ce que `dessiner` a créé est déjà détruit. Un objet oublié serait signalé à la destruction du device.
    drop(device);
    drop(debugger);
    drop(instance);

    let messages = MESSAGES.lock().unwrap();
    assert!(messages.is_empty(), "les validation layers signalent :\n{}", messages.join("\n"));

    // Les mêmes pixels que dans `006_triangle.rs`.
    let pixel = |x: usize, y: usize| pixels[y * COTE as usize + x];
    let (orange, bleu) = ([255, 51, 0, 255], [0, 0, 255, 255]);
    assert_eq!(pixel(32, 32), orange, "centre du triangle");
    assert_eq!(pixel(20, 20), orange, "coin haut gauche du triangle");
    assert_eq!(pixel(20, 44), bleu, "à gauche de la pointe du bas");
    assert_eq!(pixel(0, 0), bleu, "coin de l'image");
    assert_eq!(pixel(63, 63), bleu, "coin de l'image");
    Ok(())
}

/// Dessine le triangle dans une image, et renvoie ses pixels RVBA ligne par ligne depuis le haut.
fn dessiner(instance: &RawInstance, device: &Device, famille: u32) -> Result<Vec<[u8; 4]>, VkError> {
    let taille = VkExtent2D::new(COTE, COTE);

    // Les sommets passent par un buffer que le CPU peut remplir, puis le GPU les copie dans sa mémoire.
    let transfert = creer_buffer(device, VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_SRC_BIT, &SOMMETS)?;
    let taille_sommets = size_of_val(&SOMMETS) as u64;
    let usage_sommets = VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_DST_BIT | VkBufferUsageFlags::VK_BUFFER_USAGE_VERTEX_BUFFER_BIT;
    let sommets = Buffer::new(device, &RawBufferDescription::new(taille_sommets, usage_sommets), MemoryAccess::Gpu)?;
    let indices = creer_buffer(device, VkBufferUsageFlags::VK_BUFFER_USAGE_INDEX_BUFFER_BIT, &INDICES)?;

    // L'image dans laquelle on dessine, et le buffer dans lequel on la recopie pour la lire.
    let description = RawImageDescription {
        format: FORMAT,
        extent: VkExtent3D::from(taille),
        usage: VkImageUsageFlags::VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT | VkImageUsageFlags::VK_IMAGE_USAGE_TRANSFER_SRC_BIT,
        ..Default::default()
    };
    let image = Image::new(device, &description, MemoryAccess::Gpu)?;
    let octets = u64::from(COTE) * u64::from(COTE) * 4;
    let mut lecture = Buffer::new(device, &RawBufferDescription::new(octets, VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_DST_BIT), MemoryAccess::CpuRead)?;

    let layout = RawPipelineLayout::new(device.raw(), &RawPipelineLayoutDescription { set_layouts: &[], push_constant_ranges: &[] })?;
    let pipeline = creer_pipeline(device, &layout, taille)?;

    let command_pool = CommandPool::new(device, &CommandPoolDescription::new(famille))?;
    let commandes = command_pool.allocate_command_buffer(VkCommandBufferLevel::VK_COMMAND_BUFFER_LEVEL_PRIMARY)?;
    commandes.begin_with_usage(VkCommandBufferUsageFlags::VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT)?;

    commandes.transfer_buffer_to_buffer(&transfert, &sommets, &VkBufferCopy::full(taille_sommets), VkPipelineStageFlags::VK_PIPELINE_STAGE_VERTEX_INPUT_BIT, VkAccessFlags::VK_ACCESS_VERTEX_ATTRIBUTE_READ_BIT)?;

    assert_eq!(image.current_layout(), VkImageLayout::VK_IMAGE_LAYOUT_UNDEFINED, "une image neuve n'a pas de disposition");
    commandes.transition_image_layout(&image, VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL);
    assert_eq!(image.current_layout(), VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL);

    commandes.begin_rendering(&taille, None, &[VkRenderingAttachmentInfo::color(image.raw_image_view()?.handle(), FOND)]);
    commandes.bind_graphic_pipeline(&pipeline);
    commandes.set_viewport_and_scissor(&taille);
    commandes.bind_vertex_buffer(0, &[sommets.handle()], &[0]);
    commandes.bind_index_buffer(indices.handle(), 0, VkIndexType::VK_INDEX_TYPE_UINT16);
    commandes.draw_indexed(INDICES.len() as u32, 1, 0, 0, 0);
    commandes.end_rendering();

    // Recopier une image dans un buffer ne sert qu'aux tests : cette partie passe encore par le binding.
    commandes.transition_image_layout(&image, VkImageLayout::VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL);
    let region = VkBufferImageCopy {
        image_subresource: VkImageSubresourceLayers { aspect_mask: VkImageAspectFlags::VK_IMAGE_ASPECT_COLOR_BIT, layer_count: 1, ..Default::default() },
        image_extent: VkExtent3D::from(taille),
        ..Default::default()
    };
    copier_image_vers_buffer(instance.vulkan(), &instance.handle(), &commandes.handle(), image.handle(), lecture.handle(), &region);
    let vers_cpu = VkBufferMemoryBarrier::default().src_access_mask(VkAccessFlags::VK_ACCESS_TRANSFER_WRITE_BIT).dst_access_mask(VkAccessFlags::VK_ACCESS_HOST_READ_BIT).buffer(lecture.handle()).size(octets);
    let (copie, cpu) = (VkPipelineStageFlags::VK_PIPELINE_STAGE_TRANSFER_BIT, VkPipelineStageFlags::VK_PIPELINE_STAGE_HOST_BIT);
    // SAFETY: le command buffer est en cours d'enregistrement, et `lecture` vit jusqu'à la fin de la fonction.
    unsafe { device.raw().vulkan().v1_0().vk_cmd_pipeline_barrier(&commandes.handle(), copie, cpu, VkDependencyFlags::empty(), &[], &[vers_cpu], &[]) };

    commandes.end()?;

    let terminee = RawFence::new(device.raw(), &RawFenceDescription::default())?;
    device.graphic_queue().submit(&SubmitDescription { command_buffers: &[&commandes], ..Default::default() }, Some(&terminee))?;
    assert!(terminee.wait_for(u64::MAX)?);

    lecture.map()?;
    Ok(lecture.read()?.as_chunks::<4>().0.to_vec())
}

fn creer_buffer<T: Copy>(device: &Device, usage: VkBufferUsageFlags, valeurs: &[T]) -> Result<Buffer, VkError> {
    let mut buffer = Buffer::new(device, &RawBufferDescription::new(size_of_val(valeurs) as u64, usage), MemoryAccess::CpuWrite)?;
    buffer.map()?;
    buffer.write(valeurs)?;
    Ok(buffer)
}

/// Les shaders ne servent qu'à la création : `Drop` les détruit au retour.
fn creer_pipeline(device: &Device, layout: &RawPipelineLayout, taille: VkExtent2D) -> Result<RawPipeline, VkError> {
    let vertex_shader = ShaderModule::new(device, VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT, VERTEX_SHADER)?;
    let fragment_shader = ShaderModule::new(device, VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT, FRAGMENT_SHADER)?;

    let bindings = [VkVertexInputBindingDescription {
        binding: 0,
        stride: size_of_val(&SOMMETS[0]) as u32,
        input_rate: VkVertexInputRate::VK_VERTEX_INPUT_RATE_VERTEX,
    }];
    let attributs = [VkVertexInputAttributeDescription::new(0, 0, VkFormat::VK_FORMAT_R32G32_SFLOAT, 0), VkVertexInputAttributeDescription::new(0, 1, VkFormat::VK_FORMAT_R32G32B32_SFLOAT, 8)];

    let description = RawPipelineDescription {
        extent: taille,
        shader_modules: &[vertex_shader.raw_shader_module(), fragment_shader.raw_shader_module()],
        vertex_input_binding_description: &bindings,
        vertex_input_attribute_description: &attributs,
        color_blend_attachment_states: &[VkPipelineColorBlendAttachmentState::default()],
        dynamic_states: &[VkDynamicState::VK_DYNAMIC_STATE_VIEWPORT, VkDynamicState::VK_DYNAMIC_STATE_SCISSOR],
        rendering_color_attachment_formats: &[FORMAT],
        rasterization_culling: VkCullModeFlags::empty(), // dessine les deux faces : l'ordre des sommets est sans effet
        ..Default::default()
    };
    RawPipeline::new(device.raw(), layout, &description)
}
