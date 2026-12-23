//! Les options de VMA. Les valeurs sont comparées à celles du C++ par `tests/000_disposition.rs`.

use bitflags::bitflags;

bitflags! {
    /// Les options de l'allocateur. La plupart demandent une extension Vulkan, à activer sur le device.
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VmaAllocatorCreateFlags: u32 {
        /// Retire les verrous de VMA : un seul thread doit alors s'en servir à la fois.
        const VMA_ALLOCATOR_CREATE_EXTERNALLY_SYNCHRONIZED_BIT = 0x00000001;
        const VMA_ALLOCATOR_CREATE_KHR_DEDICATED_ALLOCATION_BIT = 0x00000002;
        const VMA_ALLOCATOR_CREATE_KHR_BIND_MEMORY2_BIT = 0x00000004;
        /// Demande la mémoire disponible au pilote, avec `VK_EXT_memory_budget`. Sinon, VMA l'estime.
        const VMA_ALLOCATOR_CREATE_EXT_MEMORY_BUDGET_BIT = 0x00000008;
        const VMA_ALLOCATOR_CREATE_AMD_DEVICE_COHERENT_MEMORY_BIT = 0x00000010;
        const VMA_ALLOCATOR_CREATE_BUFFER_DEVICE_ADDRESS_BIT = 0x00000020;
        const VMA_ALLOCATOR_CREATE_EXT_MEMORY_PRIORITY_BIT = 0x00000040;
        const VMA_ALLOCATOR_CREATE_KHR_MAINTENANCE4_BIT = 0x00000080;
        const VMA_ALLOCATOR_CREATE_KHR_MAINTENANCE5_BIT = 0x00000100;
        const VMA_ALLOCATOR_CREATE_KHR_EXTERNAL_MEMORY_WIN32_BIT = 0x00000200;
        const VMA_ALLOCATOR_CREATE_KHR_EXTENDED_FLAGS_BIT = 0x00000400;
    }
}

bitflags! {
    /// Les options d'une allocation.
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct VmaAllocationCreateFlags: u32 {
        /// Une mémoire pour cette seule ressource.
        const VMA_ALLOCATION_CREATE_DEDICATED_MEMORY_BIT = 0x00000001;
        const VMA_ALLOCATION_CREATE_NEVER_ALLOCATE_BIT = 0x00000002;
        const VMA_ALLOCATION_CREATE_MAPPED_BIT = 0x00000004;
        const VMA_ALLOCATION_CREATE_USER_DATA_COPY_STRING_BIT = 0x00000020;
        const VMA_ALLOCATION_CREATE_UPPER_ADDRESS_BIT = 0x00000040;
        const VMA_ALLOCATION_CREATE_DONT_BIND_BIT = 0x00000080;
        const VMA_ALLOCATION_CREATE_WITHIN_BUDGET_BIT = 0x00000100;
        const VMA_ALLOCATION_CREATE_CAN_ALIAS_BIT = 0x00000200;
        /// Le CPU écrit dans l'ordre, et ne lit pas : `memcpy`, par exemple.
        const VMA_ALLOCATION_CREATE_HOST_ACCESS_SEQUENTIAL_WRITE_BIT = 0x00000400;
        /// Le CPU lit, ou écrit dans le désordre.
        const VMA_ALLOCATION_CREATE_HOST_ACCESS_RANDOM_BIT = 0x00000800;
        const VMA_ALLOCATION_CREATE_HOST_ACCESS_ALLOW_TRANSFER_INSTEAD_BIT = 0x00001000;
        const VMA_ALLOCATION_CREATE_STRATEGY_MIN_MEMORY_BIT = 0x00010000;
        const VMA_ALLOCATION_CREATE_STRATEGY_MIN_TIME_BIT = 0x00020000;
        const VMA_ALLOCATION_CREATE_STRATEGY_MIN_OFFSET_BIT = 0x00040000;
    }
}

/// À quoi servira la mémoire.
///
/// Avec les valeurs `AUTO`, VMA choisit la mémoire selon l'usage de la ressource. Si le CPU doit y accéder, il faut ajouter un
/// flag `VMA_ALLOCATION_CREATE_HOST_ACCESS_*`. La documentation de VMA les recommande : les autres, sauf `UNKNOWN` et
/// `GPU_LAZILY_ALLOCATED`, sont d'anciennes valeurs.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct VmaMemoryUsage(pub i32);

impl VmaMemoryUsage {
    pub const VMA_MEMORY_USAGE_UNKNOWN: Self = Self(0);
    pub const VMA_MEMORY_USAGE_GPU_ONLY: Self = Self(1);
    pub const VMA_MEMORY_USAGE_CPU_ONLY: Self = Self(2);
    pub const VMA_MEMORY_USAGE_CPU_TO_GPU: Self = Self(3);
    pub const VMA_MEMORY_USAGE_GPU_TO_CPU: Self = Self(4);
    pub const VMA_MEMORY_USAGE_CPU_COPY: Self = Self(5);
    pub const VMA_MEMORY_USAGE_GPU_LAZILY_ALLOCATED: Self = Self(6);
    pub const VMA_MEMORY_USAGE_AUTO: Self = Self(7);
    pub const VMA_MEMORY_USAGE_AUTO_PREFER_DEVICE: Self = Self(8);
    pub const VMA_MEMORY_USAGE_AUTO_PREFER_HOST: Self = Self(9);
}
