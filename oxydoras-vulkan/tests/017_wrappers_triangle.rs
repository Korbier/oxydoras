//! Exemple : dessiner le triangle de `006_triangle.rs` avec les wrappers et toolkit, puis vérifier ses pixels.
//!
//! Les objets se détruisent tout seuls : il n'y a aucun `destroy`. L'enregistrement des commandes et leur envoi au GPU
//! passent encore par le binding, d'où les blocs `unsafe`.

mod common;

use std::ffi::CStr;
use std::sync::{Arc, Mutex};

use common::{load_vulkan, copy_image_to_buffer};
use oxydoras_vulkan::binding::constants::extensions::extension::EXT_DEBUG_UTILS_NAME;
use oxydoras_vulkan::binding::constants::layers::LAYER_KHRONOS_VALIDATION_NAME;
use oxydoras_vulkan::binding::constants::versions::VK_VERSION_1_3;
use oxydoras_vulkan::binding::vk_extension::vk_debug_utils::vk_debug_utils_messenger_create_info_ext::VkDebugUtilsMessengerCallbackDataEXT;
use oxydoras_vulkan::binding::vk_extension::vk_debug_utils::vk_flags::{VkDebugUtilsMessageSeverityFlagBitsEXT, VkDebugUtilsMessageTypeFlagBitsEXT};
use oxydoras_vulkan::binding::vk_name::VkName;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_buffer_memory_barrier::VkBufferMemoryBarrier;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_command_buffer_begin_info::VkCommandBufferBeginInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkCommandBufferLevel, VkFormat, VkImageLayout, VkIndexType, VkPipelineBindPoint, VkVertexInputRate};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_flags::{VkAccessFlags, VkBufferUsageFlags, VkCommandBufferUsageFlags, VkCullModeFlags, VkDependencyFlags, VkImageAspectFlags, VkImageUsageFlags, VkPipelineStageFlags, VkShaderStageFlags};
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
use oxydoras_vulkan::wrappers::{
    MemoryAccess, RawBufferDescription, RawCommandPool, RawCommandPoolDescription, RawDebugger, RawDebuggerDescription, RawFence, RawFenceDescription, RawImageDescription, RawInstance, RawInstanceDescription, RawPipeline,
    RawPipelineDescription, RawPipelineLayout, RawPipelineLayoutDescription,
};

const VERTEX_SHADER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/shaders/triangle.vert.spv");
const FRAGMENT_SHADER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/shaders/triangle.frag.spv");

/// Sans conversion sRGB : une couleur de 1.0 donne exactement 255.
const FORMAT: VkFormat = VkFormat::VK_FORMAT_R8G8B8A8_UNORM;
const SIDE: u32 = 64;

/// Une position (x, y), puis une couleur (r, v, b), comme dans `shaders/triangle.vert`.
const VERTICES: [[f32; 5]; 3] = [[-0.5, -0.5, 1.0, 0.2, 0.0], [0.5, -0.5, 1.0, 0.2, 0.0], [0.0, 0.5, 1.0, 0.2, 0.0]];
const INDICES: [u16; 3] = [0, 1, 2];
const BACKGROUND: [f32; 4] = [0.0, 0.0, 1.0, 1.0];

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
fn draws_a_triangle_with_the_wrappers() -> Result<(), VkError> {
    let vulkan = load_vulkan();
    let description = RawInstanceDescription {
        enabled_extension: vec![VkName::new(EXT_DEBUG_UTILS_NAME)],
        enabled_layers: vec![VkName::new(LAYER_KHRONOS_VALIDATION_NAME)],
        application_name: c"triangle avec les wrappers",
        application_version: 1,
        engine_name: c"oxydoras",
        engine_version: 1,
        api_version: VK_VERSION_1_3,
        debugger: None,
    };
    let instance = Arc::new(RawInstance::new(&vulkan, &description)?);
    // SAFETY: `receive` lit les paramètres pendant l'appel seulement, et n'appelle pas Vulkan.
    let debugger = RawDebugger::new(&instance, &unsafe { RawDebuggerDescription::new(receive) })?;

    let physical_device = PhysicalDevice::enumerate(&instance)?.into_iter().next().expect("aucun pilote Vulkan trouvé");
    let family = physical_device.raw_physical_device().queue_families().iter().position(|family| family.properties.queue_flags.is_graphics()).expect("aucune queue graphique") as u32;
    let description = DeviceDescription {
        graphic_queue_family: family,
        transfer_queue_family: family,
        compute_queue_family: family,
        present_queue_family: family,
        ..Default::default()
    };
    let device = Device::new(physical_device, &description)?;

    let pixels = draw(&instance, &device, family)?;

    // Tout ce que `draw` a créé est déjà détruit. Un objet oublié serait signalé à la destruction du device.
    drop(device);
    drop(debugger);
    drop(instance);

    let messages = MESSAGES.lock().unwrap();
    assert!(messages.is_empty(), "les validation layers signalent :\n{}", messages.join("\n"));

    // Les mêmes pixels que dans `006_triangle.rs`.
    let pixel = |x: usize, y: usize| pixels[y * SIDE as usize + x];
    let (orange, blue) = ([255, 51, 0, 255], [0, 0, 255, 255]);
    assert_eq!(pixel(32, 32), orange, "centre du triangle");
    assert_eq!(pixel(20, 20), orange, "coin haut gauche du triangle");
    assert_eq!(pixel(20, 44), blue, "à gauche de la pointe du bas");
    assert_eq!(pixel(0, 0), blue, "coin de l'image");
    assert_eq!(pixel(63, 63), blue, "coin de l'image");
    Ok(())
}

/// Dessine le triangle dans une image, et renvoie ses pixels RVBA ligne par ligne depuis le haut.
fn draw(instance: &RawInstance, device: &Device, family: u32) -> Result<Vec<[u8; 4]>, VkError> {
    let size = VkExtent2D::new(SIDE, SIDE);

    let vertices = create_buffer(device, VkBufferUsageFlags::VK_BUFFER_USAGE_VERTEX_BUFFER_BIT, &VERTICES)?;
    let indices = create_buffer(device, VkBufferUsageFlags::VK_BUFFER_USAGE_INDEX_BUFFER_BIT, &INDICES)?;

    // L'image dans laquelle on dessine, et le buffer dans lequel on la recopie pour la lire.
    let description = RawImageDescription {
        format: FORMAT,
        extent: VkExtent3D::from(size),
        usage: VkImageUsageFlags::VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT | VkImageUsageFlags::VK_IMAGE_USAGE_TRANSFER_SRC_BIT,
        ..Default::default()
    };
    let image = Image::new(device, &description, MemoryAccess::Gpu)?;
    let byte_count = u64::from(SIDE) * u64::from(SIDE) * 4;
    let mut readback = Buffer::new(device, &RawBufferDescription::new(byte_count, VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_DST_BIT), MemoryAccess::CpuRead)?;

    let layout = RawPipelineLayout::new(device.raw(), &RawPipelineLayoutDescription { set_layouts: &[], push_constant_ranges: &[] })?;
    let pipeline = create_pipeline(device, &layout, size)?;

    let command_pool = Arc::new(RawCommandPool::new(device.raw(), &RawCommandPoolDescription { queue_family_index: family })?);
    let command_buffer = command_pool.allocate_command_buffer(VkCommandBufferLevel::VK_COMMAND_BUFFER_LEVEL_PRIMARY)?;
    let commands = &command_buffer.handle();
    let vk = device.raw().vulkan().v1_0();
    let v1_3 = device.raw().vulkan().v1_3();

    // Une image neuve n'a pas de disposition : la première barrière la prépare pour le rendu, la seconde pour la copie.
    let mut to_rendering = VkImageMemoryBarrier::transition_layout(image.handle(), FORMAT, 1, 1, VkImageLayout::VK_IMAGE_LAYOUT_UNDEFINED, VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL);
    to_rendering.dst_access_mask = VkAccessFlags::VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT;
    let mut to_copy = VkImageMemoryBarrier::transition_layout(image.handle(), FORMAT, 1, 1, VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL, VkImageLayout::VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL);
    to_copy.src_access_mask = VkAccessFlags::VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT;
    to_copy.dst_access_mask = VkAccessFlags::VK_ACCESS_TRANSFER_READ_BIT;
    // Le CPU lira le buffer : il doit voir ce que le GPU y a écrit.
    let to_cpu = VkBufferMemoryBarrier::default().src_access_mask(VkAccessFlags::VK_ACCESS_TRANSFER_WRITE_BIT).dst_access_mask(VkAccessFlags::VK_ACCESS_HOST_READ_BIT).buffer(readback.handle()).size(byte_count);

    let colors = [VkRenderingAttachmentInfo::color(image.raw_image_view()?.handle(), BACKGROUND)];
    let rendering_info = VkRenderingInfo::default().render_area(VkRect2D::new(&size)).layer_count(1).color_attachments(&colors);
    let region = VkBufferImageCopy {
        image_subresource: VkImageSubresourceLayers { aspect_mask: VkImageAspectFlags::VK_IMAGE_ASPECT_COLOR_BIT, layer_count: 1, ..Default::default() },
        image_extent: VkExtent3D::from(size),
        ..Default::default()
    };

    let (top, color_output) = (VkPipelineStageFlags::VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT, VkPipelineStageFlags::VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT);
    let (copy, cpu) = (VkPipelineStageFlags::VK_PIPELINE_STAGE_TRANSFER_BIT, VkPipelineStageFlags::VK_PIPELINE_STAGE_HOST_BIT);
    let begin_info = VkCommandBufferBeginInfo::new(VkCommandBufferUsageFlags::VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT);

    // SAFETY: tous ces objets viennent de ce device et vivent jusqu'à la fin de la fonction, donc après l'attente de la
    // fence. Le command buffer est neuf.
    unsafe {
        vk.vk_begin_command_buffer(commands, &begin_info).into_result()?;
        vk.vk_cmd_pipeline_barrier(commands, top, color_output, VkDependencyFlags::empty(), &[], &[], &[to_rendering]);

        // Viewport et scissor sont figés dans le pipeline, avec la taille de l'image.
        v1_3.vk_cmd_begin_rendering(commands, &rendering_info);
        vk.vk_cmd_bind_pipeline(commands, VkPipelineBindPoint::VK_PIPELINE_BIND_POINT_GRAPHICS, pipeline.handle());
        vk.vk_cmd_bind_vertex_buffers(commands, 0, &[vertices.handle()], &[0]);
        vk.vk_cmd_bind_index_buffer(commands, indices.handle(), 0, VkIndexType::VK_INDEX_TYPE_UINT16);
        vk.vk_cmd_draw_indexed(commands, INDICES.len() as u32, 1, 0, 0, 0);
        v1_3.vk_cmd_end_rendering(commands);

        vk.vk_cmd_pipeline_barrier(commands, color_output, copy, VkDependencyFlags::empty(), &[], &[], &[to_copy]);
    }
    copy_image_to_buffer(instance.vulkan(), &instance.handle(), commands, image.handle(), readback.handle(), &region);
    // SAFETY: comme au-dessus.
    unsafe {
        vk.vk_cmd_pipeline_barrier(commands, copy, cpu, VkDependencyFlags::empty(), &[], &[to_cpu], &[]);
        vk.vk_end_command_buffer(commands).into_result()?;
    }

    let finished = RawFence::new(device.raw(), &RawFenceDescription::default())?;
    let command_buffers = [command_buffer.handle()];
    // SAFETY: les commandes sont enregistrées, et la fence est neuve.
    unsafe { vk.vk_queue_submit(&device.graphic_queue().handle(), &[VkSubmitInfo::default().command_buffers(&command_buffers)], finished.handle()) }.into_result()?;
    assert!(finished.wait_for(u64::MAX)?);

    readback.map()?;
    Ok(readback.read()?.as_chunks::<4>().0.to_vec())
}

fn create_buffer<T: Copy>(device: &Device, usage: VkBufferUsageFlags, values: &[T]) -> Result<Buffer, VkError> {
    let mut buffer = Buffer::new(device, &RawBufferDescription::new(size_of_val(values) as u64, usage), MemoryAccess::CpuWrite)?;
    buffer.map()?;
    buffer.write(values)?;
    Ok(buffer)
}

/// Les shaders ne servent qu'à la création : `Drop` les détruit au retour.
fn create_pipeline(device: &Device, layout: &RawPipelineLayout, size: VkExtent2D) -> Result<RawPipeline, VkError> {
    let vertex_shader = ShaderModule::new(device, VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT, VERTEX_SHADER)?;
    let fragment_shader = ShaderModule::new(device, VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT, FRAGMENT_SHADER)?;

    let bindings = [VkVertexInputBindingDescription {
        binding: 0,
        stride: size_of_val(&VERTICES[0]) as u32,
        input_rate: VkVertexInputRate::VK_VERTEX_INPUT_RATE_VERTEX,
    }];
    let attributes = [VkVertexInputAttributeDescription::new(0, 0, VkFormat::VK_FORMAT_R32G32_SFLOAT, 0), VkVertexInputAttributeDescription::new(0, 1, VkFormat::VK_FORMAT_R32G32B32_SFLOAT, 8)];

    let description = RawPipelineDescription {
        extent: size,
        shader_modules: &[vertex_shader.raw_shader_module(), fragment_shader.raw_shader_module()],
        vertex_input_binding_description: &bindings,
        vertex_input_attribute_description: &attributes,
        color_blend_attachment_states: &[VkPipelineColorBlendAttachmentState::default()],
        rendering_color_attachment_formats: &[FORMAT],
        rasterization_culling: VkCullModeFlags::empty(), // dessine les deux faces : l'ordre des sommets est sans effet
        ..Default::default()
    };
    RawPipeline::new(device.raw(), layout, &description)
}
