//! Exemple : dessiner le triangle de `017_wrappers_triangle.rs` avec le `CommandPool` et le `CommandBuffer` de toolkit.
//!
//! L'enregistrement et l'envoi des commandes ne passent plus par le binding. Les sommets sont copiés dans la mémoire du GPU, et
//! chaque image retient sa disposition : `transition_image_layout` n'a besoin que de la suivante.

mod common;

use std::ffi::CStr;
use std::path::Path;
use std::sync::{Arc, Mutex};

use common::{load_vulkan, copy_image_to_buffer};
use oxydoras_vulkan::binding::constants::extensions::extension::EXT_DEBUG_UTILS_NAME;
use oxydoras_vulkan::binding::constants::layers::LAYER_KHRONOS_VALIDATION_NAME;
use oxydoras_vulkan::binding::constants::versions::VK_VERSION_1_3;
use oxydoras_vulkan::binding::vk_extension::vk_debug_utils::vk_debug_utils_messenger_create_info_ext::VkDebugUtilsMessengerCallbackDataEXT;
use oxydoras_vulkan::binding::vk_extension::vk_debug_utils::vk_flags::{VkDebugUtilsMessageSeverityFlagBitsEXT, VkDebugUtilsMessageTypeFlagBitsEXT};
use oxydoras_vulkan::binding::vk_name::VkName;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkCommandBufferLevel, VkFormat, VkImageLayout, VkIndexType, VkVertexInputRate};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_flags::{VkAccessFlags, VkBufferUsageFlags, VkCullModeFlags, VkImageAspectFlags, VkImageUsageFlags, VkPipelineStageFlags, VkShaderStageFlags};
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
use oxydoras_vulkan::toolkit::pipeline::pipeline_layout::{PipelineLayout, PipelineLayoutDescription};
use oxydoras_vulkan::toolkit::pipeline::{Pipeline, PipelineDescription};
use oxydoras_vulkan::wrappers::{MemoryAccess, RawBufferDescription, RawDebugger, RawDebuggerDescription, RawFence, RawFenceDescription, RawImageDescription, RawInstance, RawInstanceDescription};

const COPY: (VkPipelineStageFlags, VkAccessFlags) = (VkPipelineStageFlags::VK_PIPELINE_STAGE_TRANSFER_BIT, VkAccessFlags::VK_ACCESS_TRANSFER_WRITE_BIT);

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
fn draws_a_triangle_with_the_command_buffer() -> Result<(), VkError> {
    let vulkan = load_vulkan();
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

    // Les sommets passent par un buffer que le CPU peut remplir, puis le GPU les copie dans sa mémoire.
    let staging = create_buffer(device, VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_SRC_BIT, &VERTICES)?;
    let vertices_size = size_of_val(&VERTICES) as u64;
    let vertex_usage = VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_DST_BIT | VkBufferUsageFlags::VK_BUFFER_USAGE_VERTEX_BUFFER_BIT;
    let vertices = Buffer::new(device, &RawBufferDescription::new(vertices_size, vertex_usage), MemoryAccess::Gpu)?;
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

    let layout = PipelineLayout::new(device, &PipelineLayoutDescription::default())?;
    let pipeline = create_pipeline(device, &layout)?;

    let command_pool = CommandPool::new(device, &CommandPoolDescription::new(family))?;
    let commands = command_pool.allocate_command_buffer(VkCommandBufferLevel::VK_COMMAND_BUFFER_LEVEL_PRIMARY)?;
    commands.begin()?;

    commands.transfer_buffer_to_buffer(&staging, &vertices, &VkBufferCopy::full(vertices_size))?;
    // Personne ne se servait de ce buffer neuf : une barrière après la copie suffit.
    commands.buffer_barrier(&vertices, COPY, (VkPipelineStageFlags::VK_PIPELINE_STAGE_VERTEX_INPUT_BIT, VkAccessFlags::VK_ACCESS_VERTEX_ATTRIBUTE_READ_BIT));

    assert_eq!(image.current_layout(), VkImageLayout::VK_IMAGE_LAYOUT_UNDEFINED, "une image neuve n'a pas de disposition");
    commands.transition_image_layout(&image, VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL);
    assert_eq!(image.current_layout(), VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL);

    commands.begin_rendering(&size, None, &[VkRenderingAttachmentInfo::color(image.raw_image_view()?.handle(), BACKGROUND)]);
    commands.bind_graphic_pipeline(&pipeline);
    commands.set_viewport_and_scissor(&size);
    commands.bind_vertex_buffers(0, &[(&vertices, 0)]);
    commands.bind_index_buffer(&indices, 0, VkIndexType::VK_INDEX_TYPE_UINT16);
    commands.draw_indexed(INDICES.len() as u32, 1, 0, 0, 0);
    commands.end_rendering();

    // Recopier une image dans un buffer ne sert qu'aux tests : cette partie passe encore par le binding.
    commands.transition_image_layout(&image, VkImageLayout::VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL);
    let region = VkBufferImageCopy {
        image_subresource: VkImageSubresourceLayers { aspect_mask: VkImageAspectFlags::VK_IMAGE_ASPECT_COLOR_BIT, layer_count: 1, ..Default::default() },
        image_extent: VkExtent3D::from(size),
        ..Default::default()
    };
    copy_image_to_buffer(instance.vulkan(), &instance.handle(), &commands.handle(), image.handle(), readback.handle(), &region);
    commands.buffer_barrier(&readback, COPY, (VkPipelineStageFlags::VK_PIPELINE_STAGE_HOST_BIT, VkAccessFlags::VK_ACCESS_HOST_READ_BIT));

    commands.end()?;

    let finished = RawFence::new(device.raw(), &RawFenceDescription::default())?;
    device.graphic_queue().submit(&SubmitDescription { command_buffers: &[&commands], ..Default::default() }, Some(&finished))?;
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

fn create_pipeline(device: &Device, layout: &PipelineLayout) -> Result<Pipeline, VkError> {
    let bindings = [VkVertexInputBindingDescription {
        binding: 0,
        stride: size_of_val(&VERTICES[0]) as u32,
        input_rate: VkVertexInputRate::VK_VERTEX_INPUT_RATE_VERTEX,
    }];
    let attributes = [VkVertexInputAttributeDescription::new(0, 0, VkFormat::VK_FORMAT_R32G32_SFLOAT, 0), VkVertexInputAttributeDescription::new(0, 1, VkFormat::VK_FORMAT_R32G32B32_SFLOAT, 8)];

    let description = PipelineDescription {
        shaders: &[(Path::new(VERTEX_SHADER), VkShaderStageFlags::VK_SHADER_STAGE_VERTEX_BIT), (Path::new(FRAGMENT_SHADER), VkShaderStageFlags::VK_SHADER_STAGE_FRAGMENT_BIT)],
        vertex_input_binding_description: &bindings,
        vertex_input_attribute_description: &attributes,
        rendering_color_attachment_formats: &[FORMAT],
        cull_mode: VkCullModeFlags::empty(), // dessine les deux faces : l'ordre des sommets est sans effet
        ..Default::default()
    };
    Pipeline::new(device, layout, &description)
}
