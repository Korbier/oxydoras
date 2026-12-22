use std::ffi::c_void;

use oxydoras_vulkan::binding::constants::extensions::extension::{
    KHR_SURFACE_NAME, KHR_SWAPCHAIN_EXTENSION_NAME, KHR_WIN32_SURFACE_NAME,
};
use oxydoras_vulkan::binding::vk_extension::vk_khr_surface::vk_flags::VkCompositeAlphaFlagsKHR;
use oxydoras_vulkan::binding::vk_extension::vk_khr_surface::vk_surface_capabilities_khr::VkSurfaceCapabilitiesKHR;
use oxydoras_vulkan::binding::vk_extension::vk_khr_surface::vk_surface_format_khr::VkSurfaceFormatKHR;
use oxydoras_vulkan::binding::vk_extension::vk_khr_surface::vk_types::VkPresentModeKHR;
use oxydoras_vulkan::binding::vk_extension::vk_khr_swapchain::vk_present_info_khr::VkPresentInfoKHR;
use oxydoras_vulkan::binding::vk_extension::vk_khr_swapchain::vk_swapchain_create_info_khr::VkSwapchainCreateInfoKHR;
use oxydoras_vulkan::binding::vk_extension::vk_khr_swapchain::vk_types::VkSharingMode;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_command_buffer_allocate_info::VkCommandBufferAllocateInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_command_buffer_begin_info::VkCommandBufferBeginInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_command_pool_create_info::VkCommandPoolCreateInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkFormat, VkImageLayout, VkResult};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_fence_create_info::VkFenceCreateInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_flags::{
    VkAccessFlags, VkCommandBufferUsageFlags, VkCommandPoolCreateFlags, VkDependencyFlags, VkImageAspectFlags,
    VkImageUsageFlags, VkPipelineStageFlags,
};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_image_memory_barrier::VkImageMemoryBarrier;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_image_view_create_info::{VkImageSubresourceRange, VkImageViewCreateInfo};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_semaphore_create_info::VkSemaphoreCreateInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_submit_info::VkSubmitInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::{VkBool32, VkExtent2D};
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::{Window, WindowId};

use crate::commun::{Contexte, Triangle, verifier};

pub fn ouvrir() {
    let boucle = EventLoop::new().expect("boucle d'événements");
    let mut application = Application::default();
    boucle.run_app(&mut application).expect("boucle d'événements");

    // La surface dépend de la fenêtre : le rendu est détruit en premier.
    if let Some((_fenetre, rendu)) = application.0.take() {
        rendu.detruire();
    }
}

/// La fenêtre et son rendu, créés quand Windows est prêt.
#[derive(Default)]
struct Application(Option<(Window, Rendu)>);

impl ApplicationHandler for Application {
    fn resumed(&mut self, boucle: &ActiveEventLoop) {
        if self.0.is_none() {
            let attributs = Window::default_attributes()
                .with_title("Oxydoras : triangle")
                .with_inner_size(PhysicalSize::new(800, 600));
            let fenetre = boucle.create_window(attributs).expect("fenêtre");
            let rendu = Rendu::new(&fenetre);
            self.0 = Some((fenetre, rendu));
        }
    }

    fn window_event(&mut self, boucle: &ActiveEventLoop, _: WindowId, evenement: WindowEvent) {
        let Some((fenetre, rendu)) = &mut self.0 else { return };
        match evenement {
            WindowEvent::CloseRequested => boucle.exit(),
            WindowEvent::Resized(_) => {
                rendu.recreer_swapchain();
                fenetre.request_redraw();
            }
            WindowEvent::RedrawRequested => {
                // Redemander un dessin fait tourner la boucle. Elle s'arrête quand la fenêtre est réduite, et
                // `Resized` la relance.
                if rendu.dessiner() {
                    fenetre.request_redraw();
                }
            }
            _ => {}
        }
    }
}

/// Une image du swapchain, avec ce qu'il faut pour y dessiner et la présenter.
struct ImageEcran {
    handle: VkNonDispatchableHandle,
    view: VkNonDispatchableHandle,
    /// Signalé quand le dessin est fini. Il en faut un par image : rien ne dit quand la présentation cesse
    /// d'utiliser le sémaphore, sauf que la même image est de nouveau acquise.
    dessinee: VkNonDispatchableHandle,
}

struct Rendu {
    contexte: Contexte,
    surface: VkNonDispatchableHandle,
    format: VkSurfaceFormatKHR,
    triangle: Triangle,
    /// Nul tant que la fenêtre est réduite.
    swapchain: VkNonDispatchableHandle,
    images: Vec<ImageEcran>,
    taille: VkExtent2D,
    command_pool: VkNonDispatchableHandle,
    commandes: [VkHandle; 1],
    /// Signalé quand l'image acquise est disponible.
    acquise: VkNonDispatchableHandle,
    /// Signalée quand le GPU a fini le dessin.
    terminee: VkNonDispatchableHandle,
}

impl Rendu {
    fn new(fenetre: &Window) -> Self {
        let contexte =
            Contexte::avec_extensions(&[KHR_SURFACE_NAME, KHR_WIN32_SURFACE_NAME], &[KHR_SWAPCHAIN_EXTENSION_NAME]);
        let vk = contexte.vulkan.v1_0();
        let device = &contexte.device;

        // 1. La surface relie Vulkan à la fenêtre Windows.
        let RawWindowHandle::Win32(win32) = fenetre.window_handle().expect("fenêtre ouverte").as_raw() else {
            panic!("ce n'est pas une fenêtre Win32");
        };
        let hinstance = win32.hinstance.expect("hinstance").get() as *mut c_void;
        let hwnd = win32.hwnd.get() as *mut c_void;
        let mut surface = VkNonDispatchableHandle::null();
        verifier(
            contexte.vulkan.khr_win32_surface().expect("activée plus haut").vk_create_win32_surface_khr(
                &contexte.instance,
                hinstance,
                hwnd,
                &mut surface,
            ),
            "vkCreateWin32SurfaceKHR",
        );

        // 2. La queue doit savoir présenter, et le format convenir à l'écran.
        let khr_surface = contexte.vulkan.khr_surface().expect("activée plus haut");
        let mut presentable = VkBool32::VK_FALSE;
        verifier(
            khr_surface.vk_get_physical_device_surface_support_khr(
                &contexte.physical_device,
                contexte.famille,
                surface,
                &mut presentable,
            ),
            "vkGetPhysicalDeviceSurfaceSupportKHR",
        );
        assert!(presentable.as_bool(), "cette queue ne sait pas présenter dans la fenêtre");
        let mut formats = Vec::new();
        verifier(
            khr_surface.vk_get_physical_device_surface_formats_khr(&contexte.physical_device, surface, &mut formats),
            "vkGetPhysicalDeviceSurfaceFormatsKHR",
        );
        // UNORM affiche les mêmes couleurs que le test. À défaut, le premier format proposé.
        let format = *formats
            .iter()
            .find(|format| {
                [VkFormat::VK_FORMAT_B8G8R8A8_UNORM, VkFormat::VK_FORMAT_R8G8B8A8_UNORM].contains(&format.format)
            })
            .unwrap_or(&formats[0]);

        // 3. De quoi enregistrer une image à la fois, en réutilisant le même command buffer.
        let info = VkCommandPoolCreateInfo {
            flags: VkCommandPoolCreateFlags::VK_COMMAND_POOL_CREATE_RESET_COMMAND_BUFFER_BIT,
            queue_family_index: contexte.famille,
            ..Default::default()
        };
        let mut command_pool = VkNonDispatchableHandle::null();
        verifier(vk.vk_create_command_pool(device, &info, &mut command_pool), "vkCreateCommandPool");
        let info =
            VkCommandBufferAllocateInfo { command_pool: command_pool.0, command_buffer_count: 1, ..Default::default() };
        let mut commandes = [VkHandle::null()];
        verifier(vk.vk_allocate_command_buffers(device, &info, &mut commandes), "vkAllocateCommandBuffers");
        let acquise = creer_semaphore(&contexte);
        let mut terminee = VkNonDispatchableHandle::null();
        verifier(vk.vk_create_fence(device, &VkFenceCreateInfo::default(), &mut terminee), "vkCreateFence");

        let triangle = Triangle::new(&contexte, format.format);
        let mut rendu = Self {
            contexte,
            surface,
            format,
            triangle,
            swapchain: VkNonDispatchableHandle::null(),
            images: Vec::new(),
            taille: VkExtent2D::default(),
            command_pool,
            commandes,
            acquise,
            terminee,
        };
        rendu.recreer_swapchain();
        rendu
    }

    /// Crée le swapchain à la taille actuelle de la fenêtre, à la place du précédent.
    fn recreer_swapchain(&mut self) {
        let vk = self.contexte.vulkan.v1_0();
        let device = &self.contexte.device;
        let khr_swapchain = self.contexte.vulkan.khr_swapchain().expect("activée à la création");
        verifier(vk.vk_device_wait_idle(device), "vkDeviceWaitIdle");
        for image in self.images.drain(..) {
            vk.vk_destroy_image_view(device, image.view);
            vk.vk_destroy_semaphore(device, image.dessinee);
        }

        let mut capacites = VkSurfaceCapabilitiesKHR::default();
        verifier(
            self.contexte
                .vulkan
                .khr_surface()
                .expect("activée à la création")
                .vk_get_physical_device_surface_capabilities_khr(
                    &self.contexte.physical_device,
                    self.surface,
                    &mut capacites,
                ),
            "vkGetPhysicalDeviceSurfaceCapabilitiesKHR",
        );
        self.taille = capacites.current_extent;
        let ancien = std::mem::take(&mut self.swapchain);

        // Une fenêtre réduite mesure 0x0, une taille interdite pour un swapchain.
        if self.taille.width() > 0 && self.taille.height() > 0 {
            // Une image de plus que le minimum évite d'attendre l'écran. `max_image_count` à 0 : pas de limite.
            let mut nombre = capacites.min_image_count + 1;
            if capacites.max_image_count > 0 {
                nombre = nombre.min(capacites.max_image_count);
            }
            let info = VkSwapchainCreateInfoKHR::default()
                .surface(self.surface)
                .min_image_count(nombre)
                .image_format(self.format.format)
                .image_color_space(self.format.color_space)
                .image_extent(self.taille)
                .image_usage(VkImageUsageFlags::VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT)
                .image_sharing_mode(VkSharingMode::VK_SHARING_MODE_EXCLUSIVE) // une seule queue s'en sert
                .pre_transform(capacites.current_transform)
                .composite_alpha(VkCompositeAlphaFlagsKHR::VK_COMPOSITE_ALPHA_OPAQUE_BIT_KHR)
                // FIFO : au rythme de l'écran, sans déchirure. C'est le seul mode garanti partout.
                .present_mode(VkPresentModeKHR::VK_PRESENT_MODE_FIFO_KHR)
                .clipped(VkBool32::VK_TRUE)
                .old_swapchain(ancien);
            verifier(khr_swapchain.vk_create_swapchain_khr(device, &info, &mut self.swapchain), "vkCreateSwapchainKHR");

            let mut handles = Vec::new();
            verifier(
                khr_swapchain.vk_get_swapchain_images_khr(device, self.swapchain, &mut handles),
                "vkGetSwapchainImagesKHR",
            );
            for handle in handles {
                let info = VkImageViewCreateInfo {
                    image: handle.0,
                    format: self.format.format,
                    subresource_range: VkImageSubresourceRange {
                        aspect_mask: VkImageAspectFlags::VK_IMAGE_ASPECT_COLOR_BIT,
                        ..Default::default()
                    },
                    ..Default::default()
                };
                let mut view = VkNonDispatchableHandle::null();
                verifier(vk.vk_create_image_view(device, &info, &mut view), "vkCreateImageView");
                self.images.push(ImageEcran { handle, view, dessinee: creer_semaphore(&self.contexte) });
            }
        }
        if !ancien.is_null() {
            khr_swapchain.vk_destroy_swapchain_khr(device, ancien);
        }
    }

    /// Dessine et présente une image. Renvoie `false` si la fenêtre est réduite.
    fn dessiner(&mut self) -> bool {
        if self.swapchain.is_null() {
            return false;
        }
        let vk = self.contexte.vulkan.v1_0();
        let device = &self.contexte.device;
        let khr_swapchain = self.contexte.vulkan.khr_swapchain().expect("activée à la création");

        // 1. Acquérir une image. Le GPU attendra le sémaphore `acquise` avant d'y écrire.
        let mut index = 0;
        let resultat = khr_swapchain.vk_acquire_next_image_khr(
            device,
            self.swapchain,
            u64::MAX,
            self.acquise,
            VkNonDispatchableHandle::null(),
            &mut index,
        );
        match resultat {
            // SUBOPTIMAL : l'image reste utilisable, et la présentation redonnera ce résultat.
            VkResult::VK_SUCCESS | VkResult::VK_SUBOPTIMAL_KHR => {}
            // La fenêtre a changé de taille : rien n'a été acquis.
            VkResult::VK_ERROR_OUT_OF_DATE_KHR => {
                self.recreer_swapchain();
                return true;
            }
            erreur => panic!("échec : vkAcquireNextImageKHR, {erreur}"),
        }
        let image = &self.images[index as usize];

        // 2. Dessiner.
        self.enregistrer(image);
        let (attendus, signales) = ([self.acquise], [image.dessinee]);
        let etapes = [VkPipelineStageFlags::VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT];
        let soumission = VkSubmitInfo::default()
            .wait_semaphores(&attendus, &etapes)
            .command_buffers(&self.commandes)
            .signal_semaphores(&signales);
        verifier(vk.vk_queue_submit(&self.contexte.queue, &[soumission], self.terminee), "vkQueueSubmit");

        // 3. Présenter, une fois le dessin fini.
        let (swapchains, index) = ([self.swapchain], [index]);
        let info = VkPresentInfoKHR::default().wait_semaphores(&signales).swapchains(&swapchains, &index);
        let resultat = khr_swapchain.vk_queue_present_khr(&self.contexte.queue, &info);

        // 4. Attendre le GPU pour réutiliser le command buffer et `acquise`. Un moteur prépare plutôt l'image
        //    suivante pendant ce temps, avec un jeu de ces objets par image en cours.
        verifier(vk.vk_wait_for_fences(device, &[self.terminee], VkBool32::VK_TRUE, u64::MAX), "vkWaitForFences");
        verifier(vk.vk_reset_fences(device, &[self.terminee]), "vkResetFences");

        match resultat {
            VkResult::VK_SUCCESS => {}
            VkResult::VK_SUBOPTIMAL_KHR | VkResult::VK_ERROR_OUT_OF_DATE_KHR => self.recreer_swapchain(),
            erreur => panic!("échec : vkQueuePresentKHR, {erreur}"),
        }
        true
    }

    fn enregistrer(&self, image: &ImageEcran) {
        let vk = self.contexte.vulkan.v1_0();
        let commandes = &self.commandes[0];
        let barriere = |avant, apres, src_stage, dst_stage, src_access_mask, dst_access_mask| {
            let mut barriere =
                VkImageMemoryBarrier::transition_layout(image.handle, self.format.format, 1, 1, avant, apres);
            barriere.src_access_mask = src_access_mask;
            barriere.dst_access_mask = dst_access_mask;
            vk.vk_cmd_pipeline_barrier(
                commandes,
                src_stage,
                dst_stage,
                VkDependencyFlags::empty(),
                &[],
                &[],
                &[barriere],
            );
        };

        // `vkBeginCommandBuffer` remet aussi le command buffer à zéro.
        let info = VkCommandBufferBeginInfo::new(VkCommandBufferUsageFlags::VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT);
        verifier(vk.vk_begin_command_buffer(commandes, &info), "vkBeginCommandBuffer");
        // Même étape de départ que l'attente de `acquise` : la transition se fait donc après elle.
        barriere(
            VkImageLayout::VK_IMAGE_LAYOUT_UNDEFINED,
            VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL,
            VkPipelineStageFlags::VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT,
            VkPipelineStageFlags::VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT,
            VkAccessFlags::empty(),
            VkAccessFlags::VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT,
        );
        self.triangle.dessiner(&self.contexte, commandes, image.view, self.taille);
        barriere(
            VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL,
            VkImageLayout::VK_IMAGE_LAYOUT_PRESENT_SRC_KHR,
            VkPipelineStageFlags::VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT,
            VkPipelineStageFlags::VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT,
            VkAccessFlags::VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT,
            VkAccessFlags::empty(),
        );
        verifier(vk.vk_end_command_buffer(commandes), "vkEndCommandBuffer");
    }

    /// Détruit tout, dans l'ordre inverse de la création. `Contexte` détruit ensuite le device et l'instance,
    /// puis signale ce que les validation layers ont trouvé.
    fn detruire(self) {
        let vk = self.contexte.vulkan.v1_0();
        let device = &self.contexte.device;
        verifier(vk.vk_device_wait_idle(device), "vkDeviceWaitIdle");
        for image in &self.images {
            vk.vk_destroy_image_view(device, image.view);
            vk.vk_destroy_semaphore(device, image.dessinee);
        }
        if !self.swapchain.is_null() {
            self.contexte
                .vulkan
                .khr_swapchain()
                .expect("activée à la création")
                .vk_destroy_swapchain_khr(device, self.swapchain);
        }
        self.triangle.detruire(&self.contexte);
        vk.vk_destroy_fence(device, self.terminee);
        vk.vk_destroy_semaphore(device, self.acquise);
        vk.vk_destroy_command_pool(device, self.command_pool);
        self.contexte
            .vulkan
            .khr_surface()
            .expect("activée à la création")
            .vk_destroy_surface_khr(&self.contexte.instance, self.surface);
    }
}

fn creer_semaphore(contexte: &Contexte) -> VkNonDispatchableHandle {
    let mut semaphore = VkNonDispatchableHandle::null();
    verifier(
        contexte.vulkan.v1_0().vk_create_semaphore(
            &contexte.device,
            &VkSemaphoreCreateInfo::default(),
            &mut semaphore,
        ),
        "vkCreateSemaphore",
    );
    semaphore
}
