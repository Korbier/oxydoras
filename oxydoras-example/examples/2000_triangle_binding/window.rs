use std::ffi::c_void;

use oxydoras_ext_vulkan::binding::constants::extensions::extension::{KHR_SURFACE_NAME, KHR_SWAPCHAIN_EXTENSION_NAME, KHR_WIN32_SURFACE_NAME};
use oxydoras_ext_vulkan::binding::vk_extension::vk_khr_surface::vk_flags::VkCompositeAlphaFlagsKHR;
use oxydoras_ext_vulkan::binding::vk_extension::vk_khr_surface::vk_surface_capabilities_khr::VkSurfaceCapabilitiesKHR;
use oxydoras_ext_vulkan::binding::vk_extension::vk_khr_surface::vk_surface_format_khr::VkSurfaceFormatKHR;
use oxydoras_ext_vulkan::binding::vk_extension::vk_khr_surface::vk_types::VkPresentModeKHR;
use oxydoras_ext_vulkan::binding::vk_extension::vk_khr_swapchain::vk_present_info_khr::VkPresentInfoKHR;
use oxydoras_ext_vulkan::binding::vk_extension::vk_khr_swapchain::vk_swapchain_create_info_khr::VkSwapchainCreateInfoKHR;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_command_buffer_allocate_info::VkCommandBufferAllocateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_command_buffer_begin_info::VkCommandBufferBeginInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_command_pool_create_info::VkCommandPoolCreateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_constants::{VkFormat, VkImageLayout, VkResult};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_fence_create_info::VkFenceCreateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_flags::{VkAccessFlags, VkCommandBufferUsageFlags, VkCommandPoolCreateFlags, VkDependencyFlags, VkImageAspectFlags, VkImageUsageFlags, VkPipelineStageFlags};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_image_memory_barrier::VkImageMemoryBarrier;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_image_view_create_info::{VkImageSubresourceRange, VkImageViewCreateInfo};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_semaphore_create_info::VkSemaphoreCreateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_submit_info::VkSubmitInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_types::{VkBool32, VkExtent2D, VkSharingMode};
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::{Window, WindowId};

use crate::context::{VulkanContext, check};
use crate::triangle::Triangle;

pub fn open() {
    let event_loop = EventLoop::new().expect("boucle d'événements");
    let mut application = Application::default();
    event_loop.run_app(&mut application).expect("boucle d'événements");

    // La surface dépend de la fenêtre : le rendu est détruit en premier.
    if let Some((_window, renderer)) = application.0.take() {
        renderer.destroy();
    }
}

/// La fenêtre et son rendu, créés quand Windows est prêt.
#[derive(Default)]
struct Application(Option<(Window, Renderer)>);

impl ApplicationHandler for Application {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.0.is_none() {
            let attributes = Window::default_attributes().with_title("Oxydoras : triangle").with_inner_size(PhysicalSize::new(800, 600));

            let window = event_loop.create_window(attributes).expect("fenêtre");
            let renderer = Renderer::new(&window);
            self.0 = Some((window, renderer));
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some((window, renderer)) = &mut self.0 else { return };
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(_) => {
                renderer.recreate_swapchain();
                window.request_redraw();
            }
            #[allow(clippy::collapsible_match)] // une garde `if renderer.draw()` cacherait le dessin
            WindowEvent::RedrawRequested => {
                // Redemander un dessin fait tourner la boucle. Elle s'arrête quand la fenêtre est réduite, et
                // `Resized` la relance.
                if renderer.draw() {
                    window.request_redraw();
                }
            }
            _ => {}
        }
    }
}

/// Une image du swapchain, avec ce qu'il faut pour y dessiner et la présenter.
struct ScreenImage {
    handle: VkNonDispatchableHandle,
    view: VkNonDispatchableHandle,
    /// Signalé quand le dessin est fini. Il en faut un par image : rien ne dit quand la présentation cesse
    /// d'utiliser le sémaphore, sauf que la même image est de nouveau acquise.
    drawn: VkNonDispatchableHandle,
}

struct Renderer {
    context: VulkanContext,
    surface: VkNonDispatchableHandle,
    format: VkSurfaceFormatKHR,
    triangle: Triangle,
    /// Nul tant que la fenêtre est réduite.
    swapchain: VkNonDispatchableHandle,
    images: Vec<ScreenImage>,
    size: VkExtent2D,
    command_pool: VkNonDispatchableHandle,
    commands: [VkHandle; 1],
    /// Signalé quand l'image acquise est disponible.
    acquired: VkNonDispatchableHandle,
    /// Signalée quand le GPU a fini le dessin.
    finished: VkNonDispatchableHandle,
}

impl Renderer {
    fn new(window: &Window) -> Self {
        let context = VulkanContext::new(&[KHR_SURFACE_NAME, KHR_WIN32_SURFACE_NAME], &[KHR_SWAPCHAIN_EXTENSION_NAME]);
        let vk = context.vulkan.v1_0();
        let device = &context.device;

        // 1. La surface relie Vulkan à la fenêtre Windows.
        let RawWindowHandle::Win32(win32) = window.window_handle().expect("fenêtre ouverte").as_raw() else {
            panic!("ce n'est pas une fenêtre Win32");
        };
        let hinstance = win32.hinstance.expect("hinstance").get() as *mut c_void;
        let hwnd = win32.hwnd.get() as *mut c_void;
        let mut surface = VkNonDispatchableHandle::null();
        check(unsafe { context.vulkan.khr_win32_surface().expect("activée plus haut").vk_create_win32_surface_khr(&context.instance, hinstance, hwnd, &mut surface) }, "vkCreateWin32SurfaceKHR");

        // 2. La queue doit savoir présenter, et le format convenir à l'écran.
        let khr_surface = context.vulkan.khr_surface().expect("activée plus haut");
        let mut presentable = VkBool32::VK_FALSE;
        check(unsafe { khr_surface.vk_get_physical_device_surface_support_khr(&context.physical_device, context.family, surface, &mut presentable) }, "vkGetPhysicalDeviceSurfaceSupportKHR");
        assert!(presentable.as_bool(), "cette queue ne sait pas présenter dans la fenêtre");
        let formats = unsafe { khr_surface.vk_get_physical_device_surface_formats_khr(&context.physical_device, surface) }.expect("vkGetPhysicalDeviceSurfaceFormatsKHR");

        // UNORM affiche les couleurs telles que le shader les écrit. À défaut, le premier format proposé.
        let format = *formats.iter().find(|format| [VkFormat::VK_FORMAT_B8G8R8A8_UNORM, VkFormat::VK_FORMAT_R8G8B8A8_UNORM].contains(&format.format)).unwrap_or(&formats[0]);

        // 3. De quoi enregistrer une image à la fois, en réutilisant le même command buffer.
        let info = VkCommandPoolCreateInfo::default().flags(VkCommandPoolCreateFlags::VK_COMMAND_POOL_CREATE_RESET_COMMAND_BUFFER_BIT).queue_family_index(context.family);
        let mut command_pool = VkNonDispatchableHandle::null();
        check(unsafe { vk.vk_create_command_pool(device, &info, &mut command_pool) }, "vkCreateCommandPool");
        let info = VkCommandBufferAllocateInfo::default().command_pool(command_pool).command_buffer_count(1);
        let mut commands = [VkHandle::null()];
        check(unsafe { vk.vk_allocate_command_buffers(device, &info, &mut commands) }, "vkAllocateCommandBuffers");
        let acquired = create_semaphore(&context);
        let mut finished = VkNonDispatchableHandle::null();
        check(unsafe { vk.vk_create_fence(device, &VkFenceCreateInfo::default(), &mut finished) }, "vkCreateFence");

        let triangle = Triangle::new(&context, format.format);
        let mut renderer = Self {
            context,
            surface,
            format,
            triangle,
            swapchain: VkNonDispatchableHandle::null(),
            images: Vec::new(),
            size: VkExtent2D::default(),
            command_pool,
            commands,
            acquired,
            finished,
        };
        renderer.recreate_swapchain();
        renderer
    }

    /// Crée le swapchain à la taille actuelle de la fenêtre, à la place du précédent.
    fn recreate_swapchain(&mut self) {
        let vk = self.context.vulkan.v1_0();
        let device = &self.context.device;
        let khr_swapchain = self.context.vulkan.khr_swapchain().expect("activée à la création");
        check(unsafe { vk.vk_device_wait_idle(device) }, "vkDeviceWaitIdle");
        for image in self.images.drain(..) {
            unsafe {
                vk.vk_destroy_image_view(device, image.view);
                vk.vk_destroy_semaphore(device, image.drawn);
            }
        }

        let mut capabilities = VkSurfaceCapabilitiesKHR::default();
        check(
            unsafe { self.context.vulkan.khr_surface().expect("activée à la création").vk_get_physical_device_surface_capabilities_khr(&self.context.physical_device, self.surface, &mut capabilities) },
            "vkGetPhysicalDeviceSurfaceCapabilitiesKHR",
        );
        self.size = capabilities.current_extent;
        let old = std::mem::take(&mut self.swapchain);

        // Une fenêtre réduite mesure 0x0, une taille interdite pour un swapchain.
        if self.size.width() > 0 && self.size.height() > 0 {
            // Une image de plus que le minimum évite d'attendre l'écran. `max_image_count` à 0 : pas de limite.
            let mut count = capabilities.min_image_count + 1;
            if capabilities.max_image_count > 0 {
                count = count.min(capabilities.max_image_count);
            }
            let info = VkSwapchainCreateInfoKHR::default()
                .surface(self.surface)
                .min_image_count(count)
                .image_format(self.format.format)
                .image_color_space(self.format.color_space)
                .image_extent(self.size)
                .image_usage(VkImageUsageFlags::VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT)
                .image_sharing_mode(VkSharingMode::VK_SHARING_MODE_EXCLUSIVE) // une seule queue s'en sert
                .pre_transform(capabilities.current_transform)
                .composite_alpha(VkCompositeAlphaFlagsKHR::VK_COMPOSITE_ALPHA_OPAQUE_BIT_KHR)
                // FIFO : au rythme de l'écran, sans déchirure. C'est le seul mode garanti partout.
                .present_mode(VkPresentModeKHR::VK_PRESENT_MODE_FIFO_KHR)
                .clipped(VkBool32::VK_TRUE)
                .old_swapchain(old);

            check(unsafe { khr_swapchain.vk_create_swapchain_khr(device, &info, &mut self.swapchain) }, "vkCreateSwapchainKHR");

            let handles = unsafe { khr_swapchain.vk_get_swapchain_images_khr(device, self.swapchain) }.expect("vkGetSwapchainImagesKHR");
            for handle in handles {
                let info = VkImageViewCreateInfo::default().image(handle).format(self.format.format).subresource_range(VkImageSubresourceRange { aspect_mask: VkImageAspectFlags::VK_IMAGE_ASPECT_COLOR_BIT, ..Default::default() });
                let mut view = VkNonDispatchableHandle::null();
                check(unsafe { vk.vk_create_image_view(device, &info, &mut view) }, "vkCreateImageView");
                self.images.push(ScreenImage { handle, view, drawn: create_semaphore(&self.context) });
            }
        }
        if !old.is_null() {
            unsafe { khr_swapchain.vk_destroy_swapchain_khr(device, old) };
        }
    }

    /// Dessine et présente une image. Renvoie `false` si la fenêtre est réduite.
    fn draw(&mut self) -> bool {
        if self.swapchain.is_null() {
            return false;
        }
        let vk = self.context.vulkan.v1_0();
        let device = &self.context.device;
        let khr_swapchain = self.context.vulkan.khr_swapchain().expect("activée à la création");

        // 1. Acquérir une image. Le GPU attendra le sémaphore `acquired` avant d'y écrire.
        let mut index = 0;
        let result = unsafe { khr_swapchain.vk_acquire_next_image_khr(device, self.swapchain, u64::MAX, self.acquired, VkNonDispatchableHandle::null(), &mut index) };
        match result {
            // SUBOPTIMAL : l'image reste utilisable, et la présentation redonnera ce résultat.
            VkResult::VK_SUCCESS | VkResult::VK_SUBOPTIMAL_KHR => {}
            // La fenêtre a changé de taille : rien n'a été acquis.
            VkResult::VK_ERROR_OUT_OF_DATE_KHR => {
                self.recreate_swapchain();
                return true;
            }
            error => panic!("échec : vkAcquireNextImageKHR, {error}"),
        }
        let image = &self.images[index as usize];

        // 2. Dessiner.
        self.record(image);
        let (wait_semaphores, signal_semaphores) = ([self.acquired], [image.drawn]);
        let wait_stages = [VkPipelineStageFlags::VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT];
        let submission = VkSubmitInfo::default().wait_semaphores(&wait_semaphores, &wait_stages).command_buffers(&self.commands).signal_semaphores(&signal_semaphores);

        check(unsafe { vk.vk_queue_submit(&self.context.queue, &[submission], self.finished) }, "vkQueueSubmit");

        // 3. Présenter, une fois le dessin fini.
        let (swapchains, index) = ([self.swapchain], [index]);
        let info = VkPresentInfoKHR::default().wait_semaphores(&signal_semaphores).swapchains(&swapchains, &index);
        let result = unsafe { khr_swapchain.vk_queue_present_khr(&self.context.queue, &info) };

        // 4. Attendre le GPU pour réutiliser le command buffer et `acquired`. Un moteur prépare plutôt l'image
        //    suivante pendant ce temps, avec un jeu de ces objets par image en cours.
        check(unsafe { vk.vk_wait_for_fences(device, &[self.finished], VkBool32::VK_TRUE, u64::MAX) }, "vkWaitForFences");
        check(unsafe { vk.vk_reset_fences(device, &[self.finished]) }, "vkResetFences");

        match result {
            VkResult::VK_SUCCESS => {}
            VkResult::VK_SUBOPTIMAL_KHR | VkResult::VK_ERROR_OUT_OF_DATE_KHR => self.recreate_swapchain(),
            error => panic!("échec : vkQueuePresentKHR, {error}"),
        }
        true
    }

    fn record(&self, image: &ScreenImage) {
        let vk = self.context.vulkan.v1_0();
        let commands = &self.commands[0];
        let barrier = |old_layout, new_layout, src_stage, dst_stage, src_access_mask, dst_access_mask| {
            let mut barrier = VkImageMemoryBarrier::transition_layout(image.handle, self.format.format, 1, 1, old_layout, new_layout);
            barrier.src_access_mask = src_access_mask;
            barrier.dst_access_mask = dst_access_mask;
            unsafe { vk.vk_cmd_pipeline_barrier(commands, src_stage, dst_stage, VkDependencyFlags::empty(), &[], &[], &[barrier]) };
        };

        // `vkBeginCommandBuffer` remet aussi le command buffer à zéro.
        let info = VkCommandBufferBeginInfo::new(VkCommandBufferUsageFlags::VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT);
        check(unsafe { vk.vk_begin_command_buffer(commands, &info) }, "vkBeginCommandBuffer");

        // Même étape de départ que l'attente de `acquired` : la transition se fait donc après elle.
        barrier(
            VkImageLayout::VK_IMAGE_LAYOUT_UNDEFINED,
            VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL,
            VkPipelineStageFlags::VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT,
            VkPipelineStageFlags::VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT,
            VkAccessFlags::empty(),
            VkAccessFlags::VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT,
        );
        self.triangle.draw(&self.context, commands, image.view, self.size);
        barrier(
            VkImageLayout::VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL,
            VkImageLayout::VK_IMAGE_LAYOUT_PRESENT_SRC_KHR,
            VkPipelineStageFlags::VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT,
            VkPipelineStageFlags::VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT,
            VkAccessFlags::VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT,
            VkAccessFlags::empty(),
        );
        check(unsafe { vk.vk_end_command_buffer(commands) }, "vkEndCommandBuffer");
    }

    /// Détruit tout, dans l'ordre inverse de la création. `VulkanContext` détruit ensuite le device et l'instance,
    /// puis signale ce que les validation layers ont trouvé.
    fn destroy(self) {
        let vk = self.context.vulkan.v1_0();
        let device = &self.context.device;
        check(unsafe { vk.vk_device_wait_idle(device) }, "vkDeviceWaitIdle");
        for image in &self.images {
            unsafe {
                vk.vk_destroy_image_view(device, image.view);
                vk.vk_destroy_semaphore(device, image.drawn);
            }
        }
        if !self.swapchain.is_null() {
            unsafe { self.context.vulkan.khr_swapchain().expect("activée à la création").vk_destroy_swapchain_khr(device, self.swapchain) };
        }
        self.triangle.destroy(&self.context);
        unsafe {
            vk.vk_destroy_fence(device, self.finished);
            vk.vk_destroy_semaphore(device, self.acquired);
            vk.vk_destroy_command_pool(device, self.command_pool);
            self.context.vulkan.khr_surface().expect("activée à la création").vk_destroy_surface_khr(&self.context.instance, self.surface);
        }
    }
}

fn create_semaphore(context: &VulkanContext) -> VkNonDispatchableHandle {
    let mut semaphore = VkNonDispatchableHandle::null();
    check(unsafe { context.vulkan.v1_0().vk_create_semaphore(&context.device, &VkSemaphoreCreateInfo::default(), &mut semaphore) }, "vkCreateSemaphore");
    semaphore
}
