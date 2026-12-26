use oxydoras_vulkan::binding::vk_library::VkLibrary;
use oxydoras_vulkan::binding::vk_vulkan::VkVulkan;

pub const VULKAN_LIB_NAME: &str = "vulkan-1.dll";

fn main() {

    let vk_lib = VkLibrary::new(VULKAN_LIB_NAME).expect("failed to load vulkan library");
    let _vulkan: VkVulkan = VkVulkan::new(&vk_lib);

    println!("Vulkan bindings loaded !")

}