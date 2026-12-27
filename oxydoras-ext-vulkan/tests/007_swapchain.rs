//! Exemple : utiliser les extensions, des messages de debug jusqu'à la présentation d'une image.
//!
//! La surface vient de `VK_EXT_headless_surface` : elle se comporte comme une fenêtre, mais n'affiche rien. Dans
//! le moteur, `khr_win32_surface()` la remplace. Beaucoup de pilotes de GPU ne la proposent pas : le test de
//! présentation est alors ignoré. lavapipe la propose.

mod common;

use std::ffi::{CStr, c_void};
use std::sync::Mutex;

use common::{EXT_HEADLESS_SURFACE_NAME, load_vulkan, create_headless_surface, extension_available, check};
use oxydoras_ext_vulkan::binding::constants::extensions::extension::{EXT_DEBUG_UTILS_NAME, KHR_SURFACE_NAME, KHR_SWAPCHAIN_EXTENSION_NAME};
use oxydoras_ext_vulkan::binding::constants::layers::LAYER_KHRONOS_VALIDATION_NAME;
use oxydoras_ext_vulkan::binding::constants::versions::VK_VERSION_1_3;
use oxydoras_ext_vulkan::binding::vk_extension::vk_debug_utils::vk_debug_utils_messenger_create_info_ext::{VkDebugUtilsMessengerCallbackDataEXT, VkDebugUtilsMessengerCreateInfoEXT};
use oxydoras_ext_vulkan::binding::vk_extension::vk_debug_utils::vk_flags::{VkDebugUtilsMessageSeverityFlagBitsEXT, VkDebugUtilsMessageTypeFlagBitsEXT};
use oxydoras_ext_vulkan::binding::vk_extension::vk_khr_surface::vk_flags::VkCompositeAlphaFlagsKHR;
use oxydoras_ext_vulkan::binding::vk_extension::vk_khr_surface::vk_surface_capabilities_khr::VkSurfaceCapabilitiesKHR;
use oxydoras_ext_vulkan::binding::vk_extension::vk_khr_surface::vk_types::VkPresentModeKHR;
use oxydoras_ext_vulkan::binding::vk_extension::vk_khr_swapchain::vk_present_info_khr::VkPresentInfoKHR;
use oxydoras_ext_vulkan::binding::vk_extension::vk_khr_swapchain::vk_swapchain_create_info_khr::VkSwapchainCreateInfoKHR;
use oxydoras_ext_vulkan::binding::vk_load_error::VkLoadError;
use oxydoras_ext_vulkan::binding::vk_name::VkName;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_application_info::VkApplicationInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_command_buffer_allocate_info::VkCommandBufferAllocateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_command_buffer_begin_info::VkCommandBufferBeginInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_command_pool_create_info::VkCommandPoolCreateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_constants::VkImageLayout;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_device_create_info::VkDeviceCreateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_device_queue_create_info::VkDeviceQueueCreateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_flags::{VkDependencyFlags, VkImageUsageFlags, VkPipelineStageFlags};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_image_memory_barrier::VkImageMemoryBarrier;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_instance_create_info::VkInstanceCreateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_semaphore_create_info::VkSemaphoreCreateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_submit_info::VkSubmitInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_types::{VkBool32, VkExtent2D};

/// Garde les messages des validation layers dans le `Mutex` donné par `p_user_data`.
unsafe extern "system" fn receive(_: VkDebugUtilsMessageSeverityFlagBitsEXT, _: VkDebugUtilsMessageTypeFlagBitsEXT, data: *const VkDebugUtilsMessengerCallbackDataEXT, p_user_data: *mut c_void) -> VkBool32 {
    // SAFETY: Vulkan donne des pointeurs valides, et `p_user_data` vise le `Mutex` du test.
    let (received, message) = unsafe { (&*(p_user_data as *const Mutex<Vec<String>>), CStr::from_ptr((*data).p_message)) };

    // Pas de `unwrap` : une panique ne doit pas traverser le code C qui nous appelle.
    if let Ok(mut received) = received.lock() {
        received.push(message.to_string_lossy().into_owned());
    }
    VkBool32::VK_FALSE
}

fn messenger_info(received: &Mutex<Vec<String>>) -> VkDebugUtilsMessengerCreateInfoEXT<'static> {
    let mut info = VkDebugUtilsMessengerCreateInfoEXT::default()
        .message_severity(VkDebugUtilsMessageSeverityFlagBitsEXT::VK_DEBUG_UTILS_MESSAGE_SEVERITY_WARNING_BIT_EXT | VkDebugUtilsMessageSeverityFlagBitsEXT::VK_DEBUG_UTILS_MESSAGE_SEVERITY_ERROR_BIT_EXT)
        .message_type(VkDebugUtilsMessageTypeFlagBitsEXT::VK_DEBUG_UTILS_MESSAGE_TYPE_VALIDATION_BIT_EXT)
        .pfn_user_callback(Some(receive));

    info.p_user_data = received as *const _ as *mut c_void;
    info
}

#[test]
fn presents_an_image_and_recreates_the_swapchain() {
    let received = Mutex::new(Vec::new());
    let vulkan = load_vulkan();
    if !extension_available(&vulkan, EXT_HEADLESS_SURFACE_NAME) {
        return;
    }

    // 1. L'instance. `messages`, chaîné ici, reçoit aussi les erreurs de sa création et de sa destruction.
    let application = VkApplicationInfo::default().api_version(VK_VERSION_1_3);
    let layers = [VkName::new(LAYER_KHRONOS_VALIDATION_NAME)];
    let extensions = [VkName::new(KHR_SURFACE_NAME), VkName::new(EXT_HEADLESS_SURFACE_NAME), VkName::new(EXT_DEBUG_UTILS_NAME)];
    let mut messages = messenger_info(&received);
    let info = VkInstanceCreateInfo::default().application_info(&application).set_enabled_layer_names(&layers).set_enabled_extension_names(&extensions).push_next(&mut messages);

    let mut instance = VkHandle::null();
    check(unsafe { vulkan.v1_0().vk_create_instance(&info, &mut instance) }, "vkCreateInstance");

    // 2. `for_instance` ajoute les extensions de l'instance.
    let vulkan = unsafe { vulkan.for_instance(&instance) }.expect("fonctions de l'instance");
    let debug = vulkan.ext_debug_utils().expect("activée plus haut");
    let mut messenger = VkNonDispatchableHandle::null();
    check(unsafe { debug.vk_create_debug_utils_messenger_ext(&instance, &messenger_info(&received), &mut messenger) }, "vkCreateDebugUtilsMessengerEXT");
    let surface = create_headless_surface(&vulkan, &instance);

    // 3. Ce que la surface accepte, avec ce GPU.
    let physical_devices = unsafe { vulkan.v1_0().vk_enumerate_physical_devices(&instance) }.expect("liste des GPU");
    let physical_device = physical_devices[0];
    let families = unsafe { vulkan.v1_0().vk_get_physical_device_queue_family_properties(&physical_device) };
    let family = families.iter().position(|family| family.queue_flags.is_graphics()).expect("queue graphique") as u32;

    let khr_surface = vulkan.khr_surface().expect("activée plus haut");
    let mut presentable = VkBool32::VK_FALSE;
    check(unsafe { khr_surface.vk_get_physical_device_surface_support_khr(&physical_device, family, surface, &mut presentable) }, "vkGetPhysicalDeviceSurfaceSupportKHR");
    assert!(presentable.as_bool());
    let mut capabilities = VkSurfaceCapabilitiesKHR::default();
    check(unsafe { khr_surface.vk_get_physical_device_surface_capabilities_khr(&physical_device, surface, &mut capabilities) }, "vkGetPhysicalDeviceSurfaceCapabilitiesKHR");
    let formats = unsafe { khr_surface.vk_get_physical_device_surface_formats_khr(&physical_device, surface) }.expect("vkGetPhysicalDeviceSurfaceFormatsKHR");
    let format = formats[0];
    let modes = unsafe { khr_surface.vk_get_physical_device_surface_present_modes_khr(&physical_device, surface) }.expect("vkGetPhysicalDeviceSurfacePresentModesKHR");
    assert!(modes.contains(&VkPresentModeKHR::VK_PRESENT_MODE_FIFO_KHR), "FIFO est garanti partout");

    // 4. Le device, puis `for_device`, qui ajoute le swapchain et garde les extensions de l'instance.
    let priorities = [1.0];
    let queues = [VkDeviceQueueCreateInfo::default().queue_family_index(family).queue_priorities(&priorities)];
    let extensions = [VkName::new(KHR_SWAPCHAIN_EXTENSION_NAME)];
    let info = VkDeviceCreateInfo::default().queue_create_infos(&queues).enabled_extension_names(&extensions);
    let mut device = VkHandle::null();
    check(unsafe { vulkan.v1_0().vk_create_device(&physical_device, &info, &mut device) }, "vkCreateDevice");
    let vulkan = unsafe { vulkan.for_device(&device) }.expect("fonctions du device");
    let vk = vulkan.v1_0();
    let khr_swapchain = vulkan.khr_swapchain().expect("activée plus haut");
    let mut queue = VkHandle::null();
    unsafe { vk.vk_get_device_queue(&device, family, 0, &mut queue) };

    // 5. Le swapchain. Ces réglages dépendent de la fenêtre et du GPU, les autres gardent leur valeur par défaut.
    let swapchain_info = |side| {
        VkSwapchainCreateInfoKHR::default()
            .surface(surface)
            .min_image_count(capabilities.min_image_count)
            .image_format(format.format)
            .image_color_space(format.color_space)
            .image_extent(VkExtent2D::new(side, side))
            .image_usage(VkImageUsageFlags::VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT)
    };
    let mut old = VkNonDispatchableHandle::null();
    check(unsafe { khr_swapchain.vk_create_swapchain_khr(&device, &swapchain_info(64), &mut old) }, "vkCreateSwapchainKHR");

    // Puis recréé, comme après un changement de taille de la fenêtre, en choisissant aussi les autres réglages.
    let info = swapchain_info(128)
        .pre_transform(capabilities.current_transform)
        .composite_alpha(VkCompositeAlphaFlagsKHR::VK_COMPOSITE_ALPHA_OPAQUE_BIT_KHR)
        .present_mode(VkPresentModeKHR::VK_PRESENT_MODE_FIFO_KHR)
        .clipped(VkBool32::VK_TRUE)
        .old_swapchain(old);
    let mut swapchain = VkNonDispatchableHandle::null();
    check(unsafe { khr_swapchain.vk_create_swapchain_khr(&device, &info, &mut swapchain) }, "vkCreateSwapchainKHR");
    unsafe { khr_swapchain.vk_destroy_swapchain_khr(&device, old) };

    let images = unsafe { khr_swapchain.vk_get_swapchain_images_khr(&device, swapchain) }.expect("vkGetSwapchainImagesKHR");
    assert!(images.len() >= capabilities.min_image_count as usize);

    // 6. Une image : l'acquérir, la préparer sur le GPU, la présenter. Les sémaphores ordonnent les trois.
    let mut acquired = VkNonDispatchableHandle::null();
    let mut ready = VkNonDispatchableHandle::null();
    check(unsafe { vk.vk_create_semaphore(&device, &VkSemaphoreCreateInfo::default(), &mut acquired) }, "vkCreateSemaphore");
    check(unsafe { vk.vk_create_semaphore(&device, &VkSemaphoreCreateInfo::default(), &mut ready) }, "vkCreateSemaphore");
    let mut index = 0;
    check(unsafe { khr_swapchain.vk_acquire_next_image_khr(&device, swapchain, u64::MAX, acquired, VkNonDispatchableHandle::null(), &mut index) }, "vkAcquireNextImageKHR");

    let info = VkCommandPoolCreateInfo::default().queue_family_index(family);
    let mut command_pool = VkNonDispatchableHandle::null();
    check(unsafe { vk.vk_create_command_pool(&device, &info, &mut command_pool) }, "vkCreateCommandPool");
    let info = VkCommandBufferAllocateInfo::default().command_pool(command_pool).command_buffer_count(1);
    let mut commands = [VkHandle::null()];
    check(unsafe { vk.vk_allocate_command_buffers(&device, &info, &mut commands) }, "vkAllocateCommandBuffers");
    check(unsafe { vk.vk_begin_command_buffer(&commands[0], &VkCommandBufferBeginInfo::default()) }, "vkBeginCommandBuffer");
    let to_present = VkImageMemoryBarrier::transition_layout(images[index as usize], format.format, 1, 1, VkImageLayout::VK_IMAGE_LAYOUT_UNDEFINED, VkImageLayout::VK_IMAGE_LAYOUT_PRESENT_SRC_KHR);
    unsafe { vk.vk_cmd_pipeline_barrier(&commands[0], VkPipelineStageFlags::VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT, VkPipelineStageFlags::VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT, VkDependencyFlags::empty(), &[], &[], &[to_present]) };
    check(unsafe { vk.vk_end_command_buffer(&commands[0]) }, "vkEndCommandBuffer");

    let (wait_semaphores, signal_semaphores) = ([acquired], [ready]);
    let wait_stages = [VkPipelineStageFlags::VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT];
    let submission = VkSubmitInfo::default().wait_semaphores(&wait_semaphores, &wait_stages).command_buffers(&commands).signal_semaphores(&signal_semaphores);

    check(unsafe { vk.vk_queue_submit(&queue, &[submission], VkNonDispatchableHandle::null()) }, "vkQueueSubmit");

    let (swapchains, index) = ([swapchain], [index]);
    let info = VkPresentInfoKHR::default().wait_semaphores(&signal_semaphores).swapchains(&swapchains, &index);
    check(unsafe { khr_swapchain.vk_queue_present_khr(&queue, &info) }, "vkQueuePresentKHR");

    // 7. Tout détruire, dans l'ordre inverse.
    check(unsafe { vk.vk_device_wait_idle(&device) }, "vkDeviceWaitIdle");
    unsafe {
        vk.vk_destroy_command_pool(&device, command_pool);
        vk.vk_destroy_semaphore(&device, ready);
        vk.vk_destroy_semaphore(&device, acquired);
        khr_swapchain.vk_destroy_swapchain_khr(&device, swapchain);
        vk.vk_destroy_device(&device);
        vulkan.khr_surface().expect("gardée par for_device").vk_destroy_surface_khr(&instance, surface);
        vulkan.ext_debug_utils().expect("gardée par for_device").vk_destroy_debug_utils_messenger_ext(&instance, messenger);
        vk.vk_destroy_instance(&instance);
    }

    let received = received.into_inner().unwrap();
    assert!(received.is_empty(), "les validation layers signalent :\n{}", received.join("\n"));
}

#[test]
fn reports_an_extension_that_is_not_enabled() {
    let vulkan = load_vulkan();
    let application = VkApplicationInfo::default().api_version(VK_VERSION_1_3);
    let info = VkInstanceCreateInfo::default().application_info(&application);
    let mut instance = VkHandle::null();
    check(unsafe { vulkan.v1_0().vk_create_instance(&info, &mut instance) }, "vkCreateInstance");
    let vulkan = unsafe { vulkan.for_instance(&instance) }.expect("fonctions de l'instance");

    // Aucune extension demandée : une erreur qui donne le nom, pas un arrêt.
    let error = vulkan.ext_debug_utils().unwrap_err();
    assert!(matches!(error, VkLoadError::Extension { name } if name == EXT_DEBUG_UTILS_NAME), "{error}");
    assert!(vulkan.khr_surface().is_err());
    assert!(vulkan.khr_win32_surface().is_err());

    let physical_devices = unsafe { vulkan.v1_0().vk_enumerate_physical_devices(&instance) }.expect("liste des GPU");
    let priorities = [1.0];
    let queues = [VkDeviceQueueCreateInfo::default().queue_priorities(&priorities)];
    let info = VkDeviceCreateInfo::default().queue_create_infos(&queues);
    let mut device = VkHandle::null();
    check(unsafe { vulkan.v1_0().vk_create_device(&physical_devices[0], &info, &mut device) }, "vkCreateDevice");
    let vulkan = unsafe { vulkan.for_device(&device) }.expect("fonctions du device");
    assert!(matches!(vulkan.khr_swapchain().unwrap_err(), VkLoadError::Extension { name } if name == KHR_SWAPCHAIN_EXTENSION_NAME));

    unsafe {
        vulkan.v1_0().vk_destroy_device(&device);
        vulkan.v1_0().vk_destroy_instance(&instance);
    }
}
