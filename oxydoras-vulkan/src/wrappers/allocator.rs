use std::sync::Arc;
use oxydoras_ext_vma::vma_flags::VmaAllocatorCreateFlags;
use oxydoras_ext_vma::vma_functions::{vmaCreateAllocator, vmaDestroyAllocator, vmaGetHeapBudgets, vmaSetCurrentFrameIndex};
use oxydoras_ext_vma::vma_types::{VmaAllocator, VmaAllocatorCreateInfo, VmaBudget, VmaVulkanFunctions};
use crate::binding::constants::limits::VK_MAX_MEMORY_HEAPS;
use crate::binding::constants::versions::VK_VERSION_1_3;
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::binding::vk_vulkan_1_0::vk_physical_device_memory_properties::VkPhysicalDeviceMemoryProperties;
use crate::errors::vk_error::VkError;
use crate::wrappers::device::RawDevice;

#[derive(Debug, Clone, Copy, Default)]
pub struct RawAllocatorDescription {
    /// Demande au pilote la mémoire disponible, au lieu de l'estimer. L'extension `VK_EXT_memory_budget` doit être activée
    /// sur le device.
    pub use_memory_budget: bool,
}

/// L'allocateur de VMA (Vulkan Memory Allocator). Un seul suffit par device.
///
/// Vulkan limite le nombre d'allocations (4096 garanties), et chacune est coûteuse. VMA réserve donc de gros blocs, que les
/// ressources se partagent. Pour en prendre une portion : `RawBuffer::with_allocator` et
/// `RawImage::with_allocator`.
#[derive(Debug)]
pub struct RawAllocator {
    vma_handle: VmaAllocator,
    device: Arc<RawDevice>,
    memory_properties: VkPhysicalDeviceMemoryProperties,
}

impl RawAllocator {
    pub fn new(device: &Arc<RawDevice>, description: &RawAllocatorDescription) -> Result<Self, VkError> {
        let (instance, physical_device) = (device.instance(), device.physical_device_handle());

        let mut flags = VmaAllocatorCreateFlags::empty();
        flags.set(VmaAllocatorCreateFlags::VMA_ALLOCATOR_CREATE_EXT_MEMORY_BUDGET_BIT, description.use_memory_budget);

        // VMA demande les autres fonctions à ces deux-là.
        // SAFETY: l'instance est valide. VMA convertit chaque fonction vers sa vraie signature.
        let vulkan_functions = VmaVulkanFunctions {
            vk_get_instance_proc_addr: unsafe { instance.vulkan().v1_0().vk_get_instance_proc_addr(&instance.handle(), c"vkGetInstanceProcAddr") },
            vk_get_device_proc_addr: unsafe { instance.vulkan().v1_0().vk_get_instance_proc_addr(&instance.handle(), c"vkGetDeviceProcAddr") },
            ..Default::default()
        };
        let create_info = VmaAllocatorCreateInfo {
            flags,
            instance: instance.handle().raw_ptr().cast(),
            physical_device: physical_device.raw_ptr().cast(),
            device: device.handle().raw_ptr().cast(),
            p_vulkan_functions: &vulkan_functions,
            // Le moteur se sert déjà des fonctions de Vulkan 1.3 : `RawDevice::new` échoue sans elles.
            vulkan_api_version: VK_VERSION_1_3,
            ..Default::default()
        };

        let mut vma_handle = VmaAllocator::null();
        // SAFETY: les handles vont ensemble, car ils viennent de `device`. La description vit jusqu'à la fin de l'appel.
        VkResult::from(unsafe { vmaCreateAllocator(&create_info, &mut vma_handle) }).into_result()?;

        let mut memory_properties = VkPhysicalDeviceMemoryProperties::default();
        // SAFETY: `physical_device` vient de cette instance.
        unsafe { instance.vulkan().v1_0().vk_get_physical_device_memory_properties(&physical_device, &mut memory_properties) };

        Ok(Self { vma_handle, device: Arc::clone(device), memory_properties })
    }

    pub fn handle(&self) -> VmaAllocator {
        self.vma_handle
    }

    pub fn device(&self) -> &Arc<RawDevice> {
        &self.device
    }

    pub(crate) fn memory_properties(&self) -> &VkPhysicalDeviceMemoryProperties {
        &self.memory_properties
    }

    /// La mémoire utilisée et disponible, dans l'ordre de `VkPhysicalDeviceMemoryProperties::memory_heaps`.
    ///
    /// Avec `use_memory_budget`, le pilote est interrogé à chaque appel : une fois par image suffit.
    pub fn heap_budgets(&self) -> Vec<VmaBudget> {
        let mut budgets = vec![VmaBudget::default(); VK_MAX_MEMORY_HEAPS];
        // SAFETY: l'allocateur est valide tant que `self` existe, et n'écrit pas plus de `VK_MAX_MEMORY_HEAPS` éléments. Le
        // numéro d'image ne sert à VMA que pour redemander la mémoire disponible.
        unsafe {
            vmaSetCurrentFrameIndex(self.vma_handle, 0);
            vmaGetHeapBudgets(self.vma_handle, budgets.as_mut_ptr());
        }
        budgets.truncate(self.memory_properties.memory_heap_count as usize);
        budgets
    }
}

impl Drop for RawAllocator {
    fn drop(&mut self) {
        // SAFETY: le handle vient de `new`, et `Drop` ne passe qu'une fois. Chaque `RawAllocation` garde un `Arc` vers lui : elles sont déjà toutes libérées.
        unsafe { vmaDestroyAllocator(self.vma_handle) };
    }
}
