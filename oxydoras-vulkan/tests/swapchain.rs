//! Exemple : utiliser les extensions, des messages de debug jusqu'à la présentation d'une image.
//!
//! La surface vient de `VK_EXT_headless_surface` : elle se comporte comme une fenêtre, mais n'affiche rien. Dans
//! le moteur, `khr_win32_surface()` la remplace.

use std::ffi::{CStr, c_void};
use std::ptr;
use std::sync::Mutex;

use oxydoras_vulkan::binding::VkVoidResult;
use oxydoras_vulkan::binding::constants::extensions::extension::{
    EXT_DEBUG_UTILS_NAME, KHR_SURFACE_NAME, KHR_SWAPCHAIN_EXTENSION_NAME,
};
use oxydoras_vulkan::binding::constants::layers::LAYER_KHRONOS_VALIDATION_NAME;
use oxydoras_vulkan::binding::constants::versions::VK_VERSION_1_3;
use oxydoras_vulkan::binding::vk_extension::vk_debug_utils::vk_debug_utils_messenger_create_info_ext::{
    VkDebugUtilsMessengerCallbackDataEXT, VkDebugUtilsMessengerCreateInfoEXT,
};
use oxydoras_vulkan::binding::vk_extension::vk_debug_utils::vk_flags::{
    VkDebugUtilsMessageSeverityFlagBitsEXT, VkDebugUtilsMessageTypeFlagBitsEXT,
};
use oxydoras_vulkan::binding::vk_extension::vk_khr_surface::vk_flags::VkCompositeAlphaFlagsKHR;
use oxydoras_vulkan::binding::vk_extension::vk_khr_surface::vk_surface_capabilities_khr::VkSurfaceCapabilitiesKHR;
use oxydoras_vulkan::binding::vk_extension::vk_khr_surface::vk_types::VkPresentModeKHR;
use oxydoras_vulkan::binding::vk_extension::vk_khr_swapchain::vk_present_info_khr::VkPresentInfoKHR;
use oxydoras_vulkan::binding::vk_extension::vk_khr_swapchain::vk_swapchain_create_info_khr::VkSwapchainCreateInfoKHR;
use oxydoras_vulkan::binding::vk_extension::vk_khr_swapchain::vk_types::VkSharingMode;
use oxydoras_vulkan::binding::vk_library::VkLibrary;
use oxydoras_vulkan::binding::vk_load_error::VkLoadError;
use oxydoras_vulkan::binding::vk_vulkan::VkVulkan;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_application_info::VkApplicationInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_command_buffer_allocate_info::VkCommandBufferAllocateInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_command_buffer_begin_info::VkCommandBufferBeginInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_command_pool_create_info::VkCommandPoolCreateInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkImageLayout, VkInfoStructureType, VkResult};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_device_create_info::VkDeviceCreateInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_device_queue_create_info::VkDeviceQueueCreateInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_flags::{VkDependencyFlags, VkImageUsageFlags, VkPipelineStageFlags};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_image_memory_barrier::VkImageMemoryBarrier;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_instance_create_info::VkInstanceCreateInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_semaphore_create_info::VkSemaphoreCreateInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_submit_info::VkSubmitInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::{VkBool32, VkExtent2D};

#[cfg(windows)]
const BIBLIOTHEQUE_VULKAN: &str = "vulkan-1.dll";
#[cfg(not(windows))]
const BIBLIOTHEQUE_VULKAN: &str = "libvulkan.so.1";

fn charger_vulkan() -> VkVulkan {
    VkVulkan::new(VkLibrary::new(BIBLIOTHEQUE_VULKAN).expect("loader Vulkan")).expect("fonctions du binding")
}

#[track_caller]
fn verifier(resultat: VkResult, action: &str) {
    assert_eq!(resultat, VkResult::VK_SUCCESS, "échec : {action}");
}

/// Garde les messages des validation layers dans le `Mutex` donné par `p_user_data`.
unsafe extern "system" fn recevoir(
    _: VkDebugUtilsMessageSeverityFlagBitsEXT,
    _: VkDebugUtilsMessageTypeFlagBitsEXT,
    donnees: *const VkDebugUtilsMessengerCallbackDataEXT,
    p_user_data: *mut c_void,
) -> VkBool32 {
    // SAFETY: Vulkan donne des pointeurs valides, et `p_user_data` vise le `Mutex` du test.
    let (recus, message) = unsafe {
        (&*(p_user_data as *const Mutex<Vec<String>>), CStr::from_ptr((*donnees).p_message))
    };
    // Pas de `unwrap` : une panique ne doit pas traverser le code C qui nous appelle.
    if let Ok(mut recus) = recus.lock() {
        recus.push(message.to_string_lossy().into_owned());
    }
    VkBool32::VK_FALSE
}

fn ecoute(recus: &Mutex<Vec<String>>) -> VkDebugUtilsMessengerCreateInfoEXT<'static> {
    let mut info = VkDebugUtilsMessengerCreateInfoEXT::default()
        .message_severity(
            VkDebugUtilsMessageSeverityFlagBitsEXT::VK_DEBUG_UTILS_MESSAGE_SEVERITY_WARNING_BIT_EXT
                | VkDebugUtilsMessageSeverityFlagBitsEXT::VK_DEBUG_UTILS_MESSAGE_SEVERITY_ERROR_BIT_EXT,
        )
        .message_type(VkDebugUtilsMessageTypeFlagBitsEXT::VK_DEBUG_UTILS_MESSAGE_TYPE_VALIDATION_BIT_EXT)
        .pfn_user_callback(Some(recevoir));
    info.p_user_data = recus as *const _ as *mut c_void;
    info
}

/// `VK_EXT_headless_surface` ne sert qu'aux tests : ses déclarations restent ici.
fn creer_surface_sans_fenetre(vulkan: &VkVulkan, instance: &VkHandle) -> VkNonDispatchableHandle {
    #[repr(C)]
    struct HeadlessSurfaceCreateInfo {
        s_type: VkInfoStructureType,
        p_next: *const c_void,
        flags: u32,
    }
    type Creer = unsafe extern "system" fn(
        VkHandle,
        *const HeadlessSurfaceCreateInfo,
        *const c_void,
        *mut VkNonDispatchableHandle,
    ) -> VkResult;

    let creer = vulkan.v1_0().vk_get_instance_proc_addr(instance, c"vkCreateHeadlessSurfaceEXT");
    // SAFETY: `Creer` est la signature de la fonction, et l'extension est activée.
    let creer = unsafe { std::mem::transmute::<VkVoidResult, Option<Creer>>(creer) }.expect("surface sans fenêtre");
    let info = HeadlessSurfaceCreateInfo { s_type: VkInfoStructureType(1_000_256_000), p_next: ptr::null(), flags: 0 };
    let mut surface = VkNonDispatchableHandle::null();
    // SAFETY: les pointeurs sont valides pendant l'appel.
    verifier(unsafe { creer(*instance, &info, ptr::null(), &mut surface) }, "vkCreateHeadlessSurfaceEXT");
    surface
}

#[test]
fn presente_une_image_et_recree_le_swapchain() {
    let recus = Mutex::new(Vec::new());
    let vulkan = charger_vulkan();

    // 1. L'instance. `messages`, chaîné ici, reçoit aussi les erreurs de sa création et de sa destruction.
    let application = VkApplicationInfo::default().api_version(VK_VERSION_1_3);
    let layers = [LAYER_KHRONOS_VALIDATION_NAME.as_ptr()];
    let extensions =
        [KHR_SURFACE_NAME.as_ptr(), c"VK_EXT_headless_surface".as_ptr(), EXT_DEBUG_UTILS_NAME.as_ptr()];
    let mut messages = ecoute(&recus);
    let info = VkInstanceCreateInfo::default()
        .application_info(&application)
        .set_enabled_layer_names(&layers)
        .set_enabled_extension_names(&extensions)
        .push_next(&mut messages);
    let mut instance = VkHandle::null();
    verifier(vulkan.v1_0().vk_create_instance(&info, &mut instance), "vkCreateInstance");

    // 2. `for_instance` ajoute les extensions de l'instance.
    let vulkan = vulkan.for_instance(&instance).expect("fonctions de l'instance");
    let debug = vulkan.ext_debug_utils().expect("activée plus haut");
    let mut messager = VkNonDispatchableHandle::null();
    verifier(
        debug.vk_create_debug_utils_messenger_ext(&instance, &ecoute(&recus), &mut messager),
        "vkCreateDebugUtilsMessengerEXT",
    );
    let surface = creer_surface_sans_fenetre(&vulkan, &instance);

    // 3. Ce que la surface accepte, avec ce GPU.
    let mut physical_devices = Vec::new();
    verifier(vulkan.v1_0().vk_enumerate_physical_devices(&instance, &mut physical_devices), "liste des GPU");
    let physical_device = physical_devices[0];
    let mut familles = Vec::new();
    vulkan.v1_0().vk_get_physical_device_queue_family_properties(&physical_device, &mut familles);
    let famille = familles.iter().position(|famille| famille.queue_flags.is_graphics()).expect("queue graphique") as u32;

    let khr_surface = vulkan.khr_surface().expect("activée plus haut");
    let mut presentable = VkBool32::VK_FALSE;
    verifier(
        khr_surface.vk_get_physical_device_surface_support_khr(&physical_device, famille, surface, &mut presentable),
        "vkGetPhysicalDeviceSurfaceSupportKHR",
    );
    assert!(presentable.as_bool());
    let mut capacites = VkSurfaceCapabilitiesKHR::default();
    verifier(
        khr_surface.vk_get_physical_device_surface_capabilities_khr(&physical_device, surface, &mut capacites),
        "vkGetPhysicalDeviceSurfaceCapabilitiesKHR",
    );
    let mut formats = Vec::new();
    verifier(
        khr_surface.vk_get_physical_device_surface_formats_khr(&physical_device, surface, &mut formats),
        "vkGetPhysicalDeviceSurfaceFormatsKHR",
    );
    let format = formats[0];
    let mut modes = Vec::new();
    verifier(
        khr_surface.vk_get_physical_device_surface_present_modes_khr(&physical_device, surface, &mut modes),
        "vkGetPhysicalDeviceSurfacePresentModesKHR",
    );
    assert!(modes.contains(&VkPresentModeKHR::VK_PRESENT_MODE_FIFO_KHR), "FIFO est garanti partout");

    // 4. Le device, puis `for_device`, qui ajoute le swapchain et garde les extensions de l'instance.
    let priorites = [1.0];
    let queues = [VkDeviceQueueCreateInfo::default().queue_family_index(famille).queue_priorities(&priorites)];
    let extensions = [KHR_SWAPCHAIN_EXTENSION_NAME.as_ptr()];
    let info = VkDeviceCreateInfo::default().queue_create_infos(&queues).enabled_extension_names(&extensions);
    let mut device = VkHandle::null();
    verifier(vulkan.v1_0().vk_create_device(&physical_device, &info, &mut device), "vkCreateDevice");
    let vulkan = vulkan.for_device(&device).expect("fonctions du device");
    let vk = vulkan.v1_0();
    let khr_swapchain = vulkan.khr_swapchain().expect("activée plus haut");
    let mut queue = VkHandle::null();
    vk.vk_get_device_queue(&device, famille, 0, &mut queue);

    // 5. Le swapchain, recréé une fois comme après un changement de taille de la fenêtre.
    let mut swapchain = VkNonDispatchableHandle::null();
    for cote in [64, 128] {
        let ancien = swapchain;
        let info = VkSwapchainCreateInfoKHR::default()
            .surface(surface)
            .min_image_count(capacites.min_image_count)
            .image_format(format.format)
            .image_color_space(format.color_space)
            .image_extent(VkExtent2D::new(cote, cote))
            .image_usage(VkImageUsageFlags::VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT)
            .image_sharing_mode(VkSharingMode::VK_SHARING_MODE_EXCLUSIVE)
            .pre_transform(capacites.current_transform)
            .composite_alpha(VkCompositeAlphaFlagsKHR::VK_COMPOSITE_ALPHA_OPAQUE_BIT_KHR)
            .present_mode(VkPresentModeKHR::VK_PRESENT_MODE_FIFO_KHR)
            .clipped(VkBool32::VK_TRUE)
            .old_swapchain(ancien);
        verifier(khr_swapchain.vk_create_swapchain_khr(&device, &info, &mut swapchain), "vkCreateSwapchainKHR");
        if !ancien.is_null() {
            khr_swapchain.vk_destroy_swapchain_khr(&device, ancien);
        }
    }
    let mut images = Vec::new();
    verifier(khr_swapchain.vk_get_swapchain_images_khr(&device, swapchain, &mut images), "vkGetSwapchainImagesKHR");
    assert!(images.len() >= capacites.min_image_count as usize);

    // 6. Une image : l'acquérir, la préparer sur le GPU, la présenter. Les sémaphores ordonnent les trois.
    let mut acquise = VkNonDispatchableHandle::null();
    let mut prete = VkNonDispatchableHandle::null();
    verifier(vk.vk_create_semaphore(&device, &VkSemaphoreCreateInfo::default(), &mut acquise), "vkCreateSemaphore");
    verifier(vk.vk_create_semaphore(&device, &VkSemaphoreCreateInfo::default(), &mut prete), "vkCreateSemaphore");
    let mut index = 0;
    verifier(
        khr_swapchain.vk_acquire_next_image_khr(
            &device,
            swapchain,
            u64::MAX,
            acquise,
            VkNonDispatchableHandle::null(),
            &mut index,
        ),
        "vkAcquireNextImageKHR",
    );

    let info = VkCommandPoolCreateInfo { queue_family_index: famille, ..Default::default() };
    let mut command_pool = VkNonDispatchableHandle::null();
    verifier(vk.vk_create_command_pool(&device, &info, &mut command_pool), "vkCreateCommandPool");
    let info =
        VkCommandBufferAllocateInfo { command_pool: command_pool.0, command_buffer_count: 1, ..Default::default() };
    let mut commandes = [VkHandle::null()];
    verifier(vk.vk_allocate_command_buffers(&device, &info, &mut commandes), "vkAllocateCommandBuffers");
    verifier(vk.vk_begin_command_buffer(&commandes[0], &VkCommandBufferBeginInfo::default()), "vkBeginCommandBuffer");
    let vers_presentation = VkImageMemoryBarrier::transition_layout(
        images[index as usize],
        format.format,
        1,
        1,
        VkImageLayout::VK_IMAGE_LAYOUT_UNDEFINED,
        VkImageLayout::VK_IMAGE_LAYOUT_PRESENT_SRC_KHR,
    );
    vk.vk_cmd_pipeline_barrier(
        &commandes[0],
        VkPipelineStageFlags::VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT,
        VkPipelineStageFlags::VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT,
        VkDependencyFlags::empty(),
        &[],
        &[],
        &[vers_presentation],
    );
    verifier(vk.vk_end_command_buffer(&commandes[0]), "vkEndCommandBuffer");

    let (attendus, signales) = ([acquise], [prete]);
    let etapes = [VkPipelineStageFlags::VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT];
    let soumission = VkSubmitInfo::default()
        .wait_semaphores(&attendus, &etapes)
        .command_buffers(&commandes)
        .signal_semaphores(&signales);
    verifier(vk.vk_queue_submit(&queue, &[soumission], VkNonDispatchableHandle::null()), "vkQueueSubmit");

    let (swapchains, index) = ([swapchain], [index]);
    let info = VkPresentInfoKHR::default().wait_semaphores(&signales).swapchains(&swapchains, &index);
    verifier(khr_swapchain.vk_queue_present_khr(&queue, &info), "vkQueuePresentKHR");

    // 7. Tout détruire, dans l'ordre inverse.
    verifier(vk.vk_device_wait_idle(&device), "vkDeviceWaitIdle");
    vk.vk_destroy_command_pool(&device, command_pool);
    vk.vk_destroy_semaphore(&device, prete);
    vk.vk_destroy_semaphore(&device, acquise);
    khr_swapchain.vk_destroy_swapchain_khr(&device, swapchain);
    vk.vk_destroy_device(&device);
    vulkan.khr_surface().expect("gardée par for_device").vk_destroy_surface_khr(&instance, surface);
    vulkan.ext_debug_utils().expect("gardée par for_device").vk_destroy_debug_utils_messenger_ext(&instance, messager);
    vk.vk_destroy_instance(&instance);

    let recus = recus.into_inner().unwrap();
    assert!(recus.is_empty(), "les validation layers signalent :\n{}", recus.join("\n"));
}

#[test]
fn signale_une_extension_non_activee() {
    let vulkan = charger_vulkan();
    let application = VkApplicationInfo::default().api_version(VK_VERSION_1_3);
    let info = VkInstanceCreateInfo::default().application_info(&application);
    let mut instance = VkHandle::null();
    verifier(vulkan.v1_0().vk_create_instance(&info, &mut instance), "vkCreateInstance");
    let vulkan = vulkan.for_instance(&instance).expect("fonctions de l'instance");

    // Aucune extension demandée : une erreur qui donne le nom, pas un arrêt.
    let erreur = vulkan.ext_debug_utils().unwrap_err();
    assert!(matches!(erreur, VkLoadError::Extension { name } if name == EXT_DEBUG_UTILS_NAME), "{erreur}");
    assert!(vulkan.khr_surface().is_err());
    assert!(vulkan.khr_win32_surface().is_err());

    let mut physical_devices = Vec::new();
    verifier(vulkan.v1_0().vk_enumerate_physical_devices(&instance, &mut physical_devices), "liste des GPU");
    let priorites = [1.0];
    let queues = [VkDeviceQueueCreateInfo::default().queue_priorities(&priorites)];
    let info = VkDeviceCreateInfo::default().queue_create_infos(&queues);
    let mut device = VkHandle::null();
    verifier(vulkan.v1_0().vk_create_device(&physical_devices[0], &info, &mut device), "vkCreateDevice");
    let vulkan = vulkan.for_device(&device).expect("fonctions du device");
    assert!(matches!(
        vulkan.khr_swapchain().unwrap_err(),
        VkLoadError::Extension { name } if name == KHR_SWAPCHAIN_EXTENSION_NAME
    ));

    vulkan.v1_0().vk_destroy_device(&device);
    vulkan.v1_0().vk_destroy_instance(&instance);
}
