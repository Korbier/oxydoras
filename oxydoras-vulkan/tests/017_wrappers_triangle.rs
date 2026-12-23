//! Exemple : dessiner le triangle de `006_triangle.rs` avec les wrappers et toolkit, puis vérifier ses pixels.
//!
//! Les objets se détruisent tout seuls : il n'y a aucun `destroy`. L'enregistrement des commandes et leur envoi au GPU
//! passent encore par le binding, d'où les blocs `unsafe`.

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
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_command_buffer_begin_info::VkCommandBufferBeginInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkCommandBufferLevel, VkFormat, VkImageLayout, VkIndexType, VkPipelineBindPoint, VkVertexInputRate};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_flags::{
    VkAccessFlags, VkBufferUsageFlags, VkCommandBufferUsageFlags, VkCullModeFlags, VkDependencyFlags, VkImageAspectFlags, VkImageUsageFlags, VkMemoryMapFlags, VkMemoryPropertyFlags, VkPipelineStageFlags, VkShaderStageFlags,
};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_image_memory_barrier::VkImageMemoryBarrier;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_pipeline_color_blend_attachment_state::VkPipelineColorBlendAttachmentState;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_pipeline_vertex_input_state_create_info::{VkVertexInputAttributeDescription, VkVertexInputBindingDescription};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_submit_info::VkSubmitInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::{VkBool32, VkBufferImageCopy, VkExtent2D, VkExtent3D, VkImageSubresourceLayers, VkRect2D};
use oxydoras_vulkan::binding::vk_vulkan_1_3::vk_rendering_attachment_info::VkRenderingAttachmentInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_3::vk_rendering_info::VkRenderingInfo;
use oxydoras_vulkan::errors::vk_error::VkError;
use oxydoras_vulkan::toolkit::buffer::Buffer;
use oxydoras_vulkan::toolkit::context::device::{Device, DeviceDescription};
use oxydoras_vulkan::toolkit::context::physical_device::PhysicalDevice;
use oxydoras_vulkan::toolkit::image::Image;
use oxydoras_vulkan::toolkit::shader_module::ShaderModule;
use oxydoras_vulkan::wrappers::buffer::RawBufferDescription;
use oxydoras_vulkan::wrappers::command_pool::{RawCommandPool, RawCommandPoolDescription};
use oxydoras_vulkan::wrappers::debugger::{RawDebugger, RawDebuggerDescription};
use oxydoras_vulkan::wrappers::fence::{RawFence, RawFenceDescription};
use oxydoras_vulkan::wrappers::image::RawImageDescription;
use oxydoras_vulkan::wrappers::instance::{RawInstance, RawInstanceDescription};
use oxydoras_vulkan::wrappers::pipeline::{RawPipeline, RawPipelineDescription};
use oxydoras_vulkan::wrappers::pipeline_layout::{RawPipelineLayout, RawPipelineLayoutDescription};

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
fn dessine_un_triangle_avec_les_wrappers() -> Result<(), VkError> {
    let vulkan = charger_vulkan();
    let description = RawInstanceDescription {
        enabled_extension: vec![VkName::new(EXT_DEBUG_UTILS_NAME)],
        enabled_layers: vec![VkName::new(LAYER_KHRONOS_VALIDATION_NAME)],
        application_name: c"triangle avec les wrappers",
        application_version: 1,
        engine_name: c"oxydoras",
        engine_version: 1,
        api_version: VK_VERSION_1_3,
    };
    let instance = Arc::new(RawInstance::new(&vulkan, &description)?);
    // SAFETY: `recevoir` lit les paramètres pendant l'appel seulement, et n'appelle pas Vulkan.
    let debugger = unsafe { RawDebugger::new(&instance, &RawDebuggerDescription { callback: Some(recevoir) }) }?;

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

    let sommets = creer_buffer(device, VkBufferUsageFlags::VK_BUFFER_USAGE_VERTEX_BUFFER_BIT, &SOMMETS)?;
    let indices = creer_buffer(device, VkBufferUsageFlags::VK_BUFFER_USAGE_INDEX_BUFFER_BIT, &INDICES)?;

    // L'image dans laquelle on dessine, et le buffer dans lequel on la recopie pour la lire.
    let description = RawImageDescription {
        format: FORMAT,
        extent: VkExtent3D::from(taille),
        usage: VkImageUsageFlags::VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT | VkImageUsageFlags::VK_IMAGE_USAGE_TRANSFER_SRC_BIT,
        memory_properties: VkMemoryPropertyFlags::VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT,
        ..Default::default()
    };
    let image = Image::new(device, &description)?;
    let octets = u64::from(COTE) * u64::from(COTE) * 4;
    let lecture = Buffer::new(device, &RawBufferDescription::new(octets, VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_DST_BIT, VkMemoryPropertyFlags::VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT))?;

    let layout = RawPipelineLayout::new(device.raw(), &RawPipelineLayoutDescription { set_layouts: &[], push_constant_ranges: &[] })?;
    let pipeline = creer_pipeline(device, &layout, taille)?;

    let command_pool = Arc::new(RawCommandPool::new(device.raw(), &RawCommandPoolDescription { queue_family_index: famille })?);
    let command_buffer = command_pool.allocate_command_buffer(VkCommandBufferLevel::VK_COMMAND_BUFFER_LEVEL_PRIMARY)?;
    let commandes = &command_buffer.handle();
    let vk = device.raw().vulkan().v1_0();
    let v1_3 = device.raw().vulkan().v1_3();

    // Une image neuve n'a pas de disposition : la première barrière la prépare pour le rendu, la seconde pour la copie.
    let mut vers_rendu = VkImageMemoryBarrier::transition_layout(image.handle(), FORMAT, 1, 1, VkImageLayout::VK_IMAGE_LAYOUT_UNDEFINED, VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL);
    vers_rendu.dst_access_mask = VkAccessFlags::VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT;
    let mut vers_copie = VkImageMemoryBarrier::transition_layout(image.handle(), FORMAT, 1, 1, VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL, VkImageLayout::VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL);
    vers_copie.src_access_mask = VkAccessFlags::VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT;
    vers_copie.dst_access_mask = VkAccessFlags::VK_ACCESS_TRANSFER_READ_BIT;
    // Le CPU lira le buffer : il doit voir ce que le GPU y a écrit.
    let vers_cpu = VkBufferMemoryBarrier::default().src_access_mask(VkAccessFlags::VK_ACCESS_TRANSFER_WRITE_BIT).dst_access_mask(VkAccessFlags::VK_ACCESS_HOST_READ_BIT).buffer(lecture.handle()).size(octets);

    let couleurs = [VkRenderingAttachmentInfo::color(image.raw_image_view()?.handle(), FOND)];
    let rendu = VkRenderingInfo::default().render_area(VkRect2D::new(&taille)).layer_count(1).color_attachments(&couleurs);
    let region = VkBufferImageCopy {
        image_subresource: VkImageSubresourceLayers { aspect_mask: VkImageAspectFlags::VK_IMAGE_ASPECT_COLOR_BIT, layer_count: 1, ..Default::default() },
        image_extent: VkExtent3D::from(taille),
        ..Default::default()
    };

    let (haut, rendu_couleur) = (VkPipelineStageFlags::VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT, VkPipelineStageFlags::VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT);
    let (copie, cpu) = (VkPipelineStageFlags::VK_PIPELINE_STAGE_TRANSFER_BIT, VkPipelineStageFlags::VK_PIPELINE_STAGE_HOST_BIT);
    let debut = VkCommandBufferBeginInfo::new(VkCommandBufferUsageFlags::VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT);

    // SAFETY: tous ces objets viennent de ce device et vivent jusqu'à la fin de la fonction, donc après l'attente de la
    // fence. Le command buffer est neuf.
    unsafe {
        vk.vk_begin_command_buffer(commandes, &debut).into_result()?;
        vk.vk_cmd_pipeline_barrier(commandes, haut, rendu_couleur, VkDependencyFlags::empty(), &[], &[], &[vers_rendu]);

        // Viewport et scissor sont figés dans le pipeline, avec la taille de l'image.
        v1_3.vk_cmd_begin_rendering(commandes, &rendu);
        vk.vk_cmd_bind_pipeline(commandes, VkPipelineBindPoint::VK_PIPELINE_BIND_POINT_GRAPHICS, pipeline.handle());
        vk.vk_cmd_bind_vertex_buffers(commandes, 0, &[sommets.handle()], &[0]);
        vk.vk_cmd_bind_index_buffer(commandes, indices.handle(), 0, VkIndexType::VK_INDEX_TYPE_UINT16);
        vk.vk_cmd_draw_indexed(commandes, INDICES.len() as u32, 1, 0, 0, 0);
        v1_3.vk_cmd_end_rendering(commandes);

        vk.vk_cmd_pipeline_barrier(commandes, rendu_couleur, copie, VkDependencyFlags::empty(), &[], &[], &[vers_copie]);
    }
    copier_image_vers_buffer(instance.vulkan(), &instance.handle(), commandes, image.handle(), lecture.handle(), &region);
    // SAFETY: comme au-dessus.
    unsafe {
        vk.vk_cmd_pipeline_barrier(commandes, copie, cpu, VkDependencyFlags::empty(), &[], &[vers_cpu], &[]);
        vk.vk_end_command_buffer(commandes).into_result()?;
    }

    let terminee = RawFence::new(device.raw(), &RawFenceDescription::default())?;
    let command_buffers = [command_buffer.handle()];
    // SAFETY: les commandes sont enregistrées, et la fence est neuve.
    unsafe { vk.vk_queue_submit(&device.raw_graphic_queue().handle(), &[VkSubmitInfo::default().command_buffers(&command_buffers)], terminee.handle()) }.into_result()?;
    assert!(terminee.wait_for(u64::MAX)?);

    lire(device, &lecture, octets as usize)
}

fn creer_buffer<T: Copy>(device: &Device, usage: VkBufferUsageFlags, valeurs: &[T]) -> Result<Buffer, VkError> {
    let mut buffer = Buffer::new(device, &RawBufferDescription::new(size_of_val(valeurs) as u64, usage, VkMemoryPropertyFlags::VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT))?;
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
        rendering_color_attachment_formats: &[FORMAT],
        rasterization_culling: VkCullModeFlags::empty(), // dessine les deux faces : l'ordre des sommets est sans effet
        ..Default::default()
    };
    RawPipeline::new(device.raw(), layout, &description)
}

/// `Buffer` de toolkit ne sait qu'écrire : la lecture passe par le binding. Le GPU doit avoir fini.
fn lire(device: &Device, buffer: &Buffer, octets: usize) -> Result<Vec<[u8; 4]>, VkError> {
    let vk = device.raw().vulkan().v1_0();
    let (device, memoire) = (device.raw().handle(), buffer.raw_device_memory().handle());
    let mut donnees = std::ptr::null_mut();

    // SAFETY: la mémoire est `HOST_VISIBLE`, contient au moins `octets`, et ce buffer n'est pas encore mappé. Les pixels
    // sont copiés avant `vk_unmap_memory`.
    unsafe {
        vk.vk_map_memory(&device, memoire, 0, octets as u64, VkMemoryMapFlags::empty(), &mut donnees).into_result()?;
        let pixels = std::slice::from_raw_parts(donnees.cast::<u8>(), octets).as_chunks::<4>().0.to_vec();
        vk.vk_unmap_memory(&device, memoire);
        Ok(pixels)
    }
}
