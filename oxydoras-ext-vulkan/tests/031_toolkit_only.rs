//! Exemple : se servir du moteur avec toolkit seulement, comme le fait un autre crate. Aucun `use` de `wrappers` ni de `binding`.
//!
//! Un programme sans fenêtre : l'instance, le GPU, puis deux envois. Le premier efface une image, le second attend son sémaphore et
//! s'en sert. La fence dit au CPU quand tout est fini.
//!
//! La feature `low-level` est active pendant les tests : ce fichier montre ce qu'il faut écrire, mais ne prouve pas que les wrappers
//! sont cachés. Compiler `oxydoras-example`, qui n'a pas la feature, le vérifie.

mod common;

use std::ffi::{CStr, c_void};
use std::sync::Mutex;

use common::load_vulkan;
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::buffer::{Buffer, BufferDescription};
use oxydoras_ext_vulkan::toolkit::command::command_pool::{CommandPool, CommandPoolDescription};
use oxydoras_ext_vulkan::toolkit::context::device::{Device, DeviceDescription};
use oxydoras_ext_vulkan::toolkit::context::device_selector::DeviceSelector;
use oxydoras_ext_vulkan::toolkit::context::instance::{DebuggerDescription, Instance, InstanceDescription};
use oxydoras_ext_vulkan::toolkit::context::queue::SubmitDescription;
use oxydoras_ext_vulkan::toolkit::descriptor_set::descriptor_set_linkable::DescriptorResource;
use oxydoras_ext_vulkan::toolkit::image::sampler::{Sampler, SamplerDescription};
use oxydoras_ext_vulkan::toolkit::image::{Image, ImageDescription};
use oxydoras_ext_vulkan::toolkit::memory::MemoryAccess;
use oxydoras_ext_vulkan::toolkit::sync::fence::{Fence, FenceDescription};
use oxydoras_ext_vulkan::toolkit::sync::semaphore::Semaphore;
use oxydoras_ext_vulkan::toolkit::vk::{
    VkBool32, VkBufferUsageFlags, VkCommandBufferLevel, VkDebugUtilsMessageSeverityFlagBitsEXT, VkDebugUtilsMessageTypeFlagBitsEXT, VkDebugUtilsMessengerCallbackDataEXT, VkExtent2D, VkExtent3D, VkFormat, VkImageLayout, VkImageUsageFlags,
    VkPipelineStageFlags, VkRenderingAttachmentInfo,
};

/// Les fautes signalées par les validation layers.
static MESSAGES: Mutex<Vec<String>> = Mutex::new(Vec::new());

unsafe extern "system" fn receive(_: VkDebugUtilsMessageSeverityFlagBitsEXT, _: VkDebugUtilsMessageTypeFlagBitsEXT, data: *const VkDebugUtilsMessengerCallbackDataEXT, _: *mut c_void) -> VkBool32 {
    // SAFETY: Vulkan donne des pointeurs valides pendant l'appel.
    let message = unsafe { CStr::from_ptr((*data).p_message) };
    if let Ok(mut messages) = MESSAGES.lock() {
        messages.push(message.to_string_lossy().into_owned());
    }
    VkBool32::VK_FALSE
}

#[test]
fn uses_only_toolkit() -> Result<(), VkError> {
    // SAFETY: `receive` lit les paramètres pendant l'appel seulement, et n'appelle pas Vulkan.
    let debugger = unsafe { DebuggerDescription::new(receive) };
    // Dans un programme : `VkVulkan::new(VkLibrary::system()?)?`.
    let instance = Instance::new(&load_vulkan(), &InstanceDescription { application_name: c"toolkit seul", application_version: 1, extensions: &[], debugger: Some(debugger) })?;

    // Sans fenêtre, donc sans surface.
    let (physical_device, description) = DeviceSelector::select(&instance, None, &DeviceDescription::default())?;
    let device = Device::new(physical_device, &description)?;
    submit_twice(&device)?;

    drop(device);
    drop(instance);
    let messages = MESSAGES.lock().unwrap();
    assert!(messages.is_empty(), "les validation layers signalent :\n{}", messages.join("\n"));
    Ok(())
}

fn submit_twice(device: &Device) -> Result<(), VkError> {
    // Les limites du GPU, garanties par Vulkan à ces valeurs au moins.
    let limits = &device.physical_device().properties().limits;
    assert!(limits.max_image_dimension2d >= 4096);

    let size = VkExtent2D::new(16, 8);
    let usage = VkImageUsageFlags::VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT | VkImageUsageFlags::VK_IMAGE_USAGE_SAMPLED_BIT;
    let image = Image::new(device, &ImageDescription { format: VkFormat::VK_FORMAT_R8G8B8A8_UNORM, extent: VkExtent3D::from(size), usage, ..Default::default() }, MemoryAccess::Gpu)?;
    assert_eq!((image.extent().width(), image.extent().height()), (16, 8));

    let buffer = Buffer::new(device, &BufferDescription::new(100, VkBufferUsageFlags::VK_BUFFER_USAGE_UNIFORM_BUFFER_BIT), MemoryAccess::CpuWrite)?;
    assert_eq!(buffer.size(), 100);
    // Les deux ressources, vues par l'allocateur de toolkit.
    let budgets = device.memory_budgets();
    assert_eq!(budgets.iter().map(|memory| memory.statistics.allocation_count).sum::<u32>(), 2);

    // De quoi donner l'image à un shader : voir `028_descriptor_sets.rs`.
    let sampler = Sampler::new(device, &SamplerDescription::default())?;
    assert!(matches!(DescriptorResource::texture(&image, &sampler)?, DescriptorResource::Texture { .. }));

    let queue = device.graphic_queue();
    let command_pool = CommandPool::new(device, &CommandPoolDescription::new(queue.queue_family_index()))?;
    let clear = command_pool.allocate_command_buffer(VkCommandBufferLevel::VK_COMMAND_BUFFER_LEVEL_PRIMARY)?;
    clear.begin()?;
    clear.transition_image_layout(&image, VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL);
    clear.begin_rendering(&size, None, &[VkRenderingAttachmentInfo::color(image.image_view()?.handle(), [1.0; 4])]);
    clear.end_rendering();
    clear.end()?;
    let read = command_pool.allocate_command_buffer(VkCommandBufferLevel::VK_COMMAND_BUFFER_LEVEL_PRIMARY)?;
    read.begin()?;
    read.transition_image_layout(&image, VkImageLayout::VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL);
    read.end()?;

    // Le sémaphore ordonne les deux envois sur le GPU, la fence prévient le CPU à la fin du second.
    let cleared = Semaphore::new(device)?;
    let finished = Fence::new(device, &FenceDescription::default())?;
    assert!(!finished.wait_for(0)?, "rien n'est encore envoyé");
    queue.submit(&SubmitDescription { command_buffers: &[&clear], signal_semaphores: &[&cleared], ..Default::default() }, None)?;
    let wait = [(&cleared, VkPipelineStageFlags::VK_PIPELINE_STAGE_ALL_COMMANDS_BIT)];
    queue.submit(&SubmitDescription { command_buffers: &[&read], wait_semaphores: &wait, ..Default::default() }, Some(&finished))?;
    assert!(finished.wait_for(u64::MAX)?);

    // Prête pour un autre envoi.
    finished.reset()?;
    assert!(!finished.wait_for(0)?);
    device.wait_idle()
}
