# 10. Les wrappers

[Sommaire](README.md) · Précédent : [Erreurs et dépannage](09-erreurs.md) · Suivant : [Le binding](11-binding.md)

Cette page s'adresse à qui modifie `oxydoras-ext-vulkan`. **Pour se servir du crate, [toolkit](README.md#sommaire) suffit** : les wrappers sont privés, sauf avec la feature `low-level`, réservée aux tests.

## Le rôle

Un wrapper gère **un seul** objet Vulkan. Il garantit que :

- son handle est valide tant qu'il existe, et détruit une seule fois ;
- ses parents vivent plus longtemps que lui, grâce à un `Arc` ;
- un seul thread s'en sert.

Il ne fait aucun choix : tous les réglages viennent de sa description. C'est la couche où se trouvent la plupart des blocs `unsafe`, chacun avec un commentaire `SAFETY`.

## Les objets

| Wrapper | Objet Vulkan | Créé par | `Drop` | Dans toolkit |
| --- | --- | --- | --- | --- |
| `RawInstance` | `VkInstance` | `new(&VkVulkan, …)` | Le détruit | `Instance` |
| `RawDebugger` | `VkDebugUtilsMessengerEXT` | `new(&instance, …)` | Le détruit | `Instance` |
| `RawPhysicalDevice` | `VkPhysicalDevice` | `enumerate(&instance)` | Rien : il appartient à l'instance | `PhysicalDevice` |
| `RawDevice` | `VkDevice` | `new(&physical_device, …)` | Le détruit | `Device` |
| `RawQueue` | `VkQueue` | `new(&device, famille)` | Rien : elle appartient au device | `Queue` |
| `RawSurface` | `VkSurfaceKHR` | `from_handle(&instance, …)` | La détruit | `Surface` |
| `RawSwapChain` | `VkSwapchainKHR` | `new(&device, &surface, …)` | Le détruit | `SwapChain` |
| `RawSwapChainImage` | `VkImage` et sa `VkImageView` | `new(&swap_chain, index)` | Détruit la vue seulement | `SwapChainImage` |
| `RawAllocator` | `VmaAllocator` | `new(&device, …)` | Le détruit | `Device` |
| `RawAllocation` | `VmaAllocation` | `with_allocator` d'un buffer ou d'une image | Rend la mémoire | `Buffer`, `Image` |
| `RawDeviceMemory` | `VkDeviceMemory` | `new(&device, …)` | La libère | Aucun : VMA s'en charge |
| `RawBuffer` | `VkBuffer` | `new` ou `with_allocator` | Le détruit | `Buffer` |
| `RawImage` | `VkImage` | `new` ou `with_allocator` | La détruit | `Image` |
| `RawImageView` | `VkImageView` | `new(&image, …)` | La détruit | `ImageView` |
| `RawSampler` | `VkSampler` | `new(&device, …)` | Le détruit | `Sampler` |
| `RawCommandPool` | `VkCommandPool` | `new(&device, …)` | Le détruit | `CommandPool` |
| `RawCommandBuffer` | `VkCommandBuffer` | `allocate_command_buffer` du pool | Rend sa place au pool | `CommandBuffer` |
| `RawFence` | `VkFence` | `new(&device, …)` | La détruit | `Fence` |
| `RawSemaphore` | `VkSemaphore` | `new(&device)` | Le détruit | `Semaphore` |
| `RawQueryPool` | `VkQueryPool` | `new(&device, nombre)` | Le détruit | `TimestampPool` |
| `RawShaderModule` | `VkShaderModule` | `new(&device, …)`, avec du SPIR-V | Le détruit | `ShaderModule` |
| `RawPipelineLayout` | `VkPipelineLayout` | `new(&device, …)` | Le détruit | `PipelineLayout` |
| `RawPipeline` | `VkPipeline` | `new(&device, &layout, …)` | Le détruit | `Pipeline` |
| `RawDescriptorSetLayout` | `VkDescriptorSetLayout` | `new(&device, …)` | Le détruit | `DescriptorSetLayout` |
| `RawDescriptorPool` | `VkDescriptorPool` | `new(&device, …)` | Le détruit | `DescriptorPool` |
| `RawDescriptorSet` | `VkDescriptorSet` | `allocate_descriptor_set` du pool | Rien : le pool le libère | `DescriptorSet` |

Tous s'importent directement depuis `wrappers`, et s'affichent avec leur nom et leur handle, comme `RawBuffer[@0x7f…]`.

### Exemple

Créer un buffer et sa mémoire à la main montre ce que `Buffer::new` évite d'écrire :

```rust
use std::sync::Arc;
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::context::device::Device;
use oxydoras_ext_vulkan::toolkit::vk::{VkBufferUsageFlags, VkMemoryPropertyFlags};
use oxydoras_ext_vulkan::wrappers::{RawBuffer, RawBufferDescription, RawDeviceMemory, RawDeviceMemoryDescription};

fn create_raw_buffer(device: &Device, size: u64) -> Result<RawBuffer, VkError> {
    let mut buffer = RawBuffer::new(device.raw(), &RawBufferDescription::new(size, VkBufferUsageFlags::VK_BUFFER_USAGE_VERTEX_BUFFER_BIT))?;

    // Vulkan dit la taille réelle et les types de mémoire possibles. À nous de choisir.
    let requirements = buffer.memory_requirements();
    let memory_type_index = device.physical_device().find_memory_type(requirements.memory_type_bits, VkMemoryPropertyFlags::VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT)?;
    let memory = Arc::new(RawDeviceMemory::new(device.raw(), &RawDeviceMemoryDescription { size: requirements.size, memory_type_index })?);

    // Le buffer garde sa mémoire en vie.
    buffer.bind(&memory, 0)?;
    Ok(buffer)
}
```

`RawBuffer::with_allocator` fait la même chose avec VMA, et c'est elle que toolkit appelle.

Le test [`013_wrappers.rs`](../../oxydoras-ext-vulkan/tests/013_wrappers.rs) crée presque tous les wrappers, de l'instance au pipeline. [`015_wrappers_swapchain.rs`](../../oxydoras-ext-vulkan/tests/015_wrappers_swapchain.rs) ajoute le swapchain, et [`021_vma.rs`](../../oxydoras-ext-vulkan/tests/021_vma.rs) la mémoire.

## Le modèle

Tous les wrappers sont écrits de la même façon. Voici celui d'un sémaphore, à copier pour un nouvel objet :

```rust
use std::sync::Arc;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_semaphore_create_info::VkSemaphoreCreateInfo;
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::wrappers::RawDevice;

#[derive(Debug)]
pub struct RawSemaphore {
    vk_handle: VkNonDispatchableHandle,
    device: Arc<RawDevice>,
}

impl RawSemaphore {
    pub fn new(device: &Arc<RawDevice>) -> Result<Self, VkError> {
        let create_info = VkSemaphoreCreateInfo::default();

        let mut vk_handle = VkNonDispatchableHandle::default();
        // SAFETY: le device est valide, et la description ne contient que des données qui vivent jusqu'à la fin de l'appel.
        unsafe { device.vulkan().v1_0().vk_create_semaphore(&device.handle(), &create_info, &mut vk_handle) }.into_result()?;

        Ok(Self { vk_handle, device: Arc::clone(device) })
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle
    }
}

impl Drop for RawSemaphore {
    fn drop(&mut self) {
        // SAFETY: le handle vient de `new`, et `Drop` ne passe qu'une fois. Le GPU ne doit plus s'en servir : voir `wrappers`.
        unsafe { self.device.vulkan().v1_0().vk_destroy_semaphore(&self.device.handle(), self.vk_handle) };
    }
}
```

(Dans le crate, les `use` commencent par `crate::`.)

- Le handle reste une variable locale jusqu'au succès. La structure n'est construite qu'ensuite : `Drop` ne voit donc jamais un handle nul.
- Les champs sont privés, avec des accesseurs.
- Ni `Clone`, ni `Copy`, ni `Default` : deux copies détruiraient deux fois le même objet.
- L'enfant garde un `Arc` de son parent, et passe par lui pour appeler Vulkan.
- `into_result()` change tout code différent de `VK_SUCCESS` en erreur. Il ne convient pas aux fonctions qui ont plusieurs réponses normales, comme `vkWaitForFences`.

Pour finir : un `pub use` dans le `mod.rs` de son domaine, et une ligne dans `macro_display.rs`.
