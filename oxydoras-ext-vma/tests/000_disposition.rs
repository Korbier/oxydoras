//! Compare le binding à VMA : la taille et l'alignement de chaque structure, la place de chaque champ, et la valeur de
//! chaque constante, tels que le compilateur C++ les voit (`cpp/disposition.cpp`).
//!
//! Un champ mal recopié ne donne pas d'erreur à la compilation : VMA lirait ou écrirait au mauvais endroit.
//!
//! Ne demande ni Vulkan ni GPU. Les fonctions sont essayées pour de vrai dans `oxydoras-vulkan/tests`.

use std::ffi::{CStr, c_char};
use std::slice;

use oxydoras_ext_vma::vma_flags::{VmaAllocationCreateFlags, VmaAllocatorCreateFlags, VmaMemoryUsage};
use oxydoras_ext_vma::vma_types::{VmaAllocation, VmaAllocationCreateInfo, VmaAllocationInfo, VmaAllocator, VmaAllocatorCreateInfo, VmaBudget, VmaPool, VmaStatistics, VmaVulkanFunctions};

#[repr(C)]
struct Mesure {
    nom: *const c_char,
    valeurs: [u64; 2],
}

unsafe extern "C" {
    fn oxydoras_vma_mesures(nombre: *mut usize) -> *const Mesure;
}

/// La même liste que dans `disposition.cpp`, vue par Rust. Le nom des champs est celui de Rust.
#[derive(Default)]
struct Liste(Vec<(String, [u64; 2])>);

impl Liste {
    fn ajouter(&mut self, nom: &str, valeurs: [usize; 2]) {
        self.0.push((nom.to_string(), valeurs.map(|valeur| valeur as u64)));
    }
}

macro_rules! structure {
    ($liste:ident, $type:ident $(, $champ:ident)*) => {
        $liste.ajouter(stringify!($type), [size_of::<$type>(), align_of::<$type>()]);
        // Oublier un champ ici ne compile pas.
        let $type { $($champ),* } = $type::default();
        $($liste.ajouter(concat!(stringify!($type), ".", stringify!($champ)), [std::mem::offset_of!($type, $champ), size_of_val(&$champ)]);)*
    };
}

/// `vk_bind_buffer_memory_2_khr` et `vkBindBufferMemory2KHR` donnent le même nom.
fn nom_commun(nom: &str) -> String {
    nom.replace('_', "").to_lowercase()
}

#[test]
fn le_binding_a_la_meme_disposition_que_vma() {
    let mut rust = Liste::default();
    rust.ajouter("VmaAllocator", [size_of::<VmaAllocator>(), align_of::<VmaAllocator>()]);
    rust.ajouter("VmaAllocation", [size_of::<VmaAllocation>(), align_of::<VmaAllocation>()]);
    rust.ajouter("VmaPool", [size_of::<VmaPool>(), align_of::<VmaPool>()]);
    rust.ajouter("VmaMemoryUsage", [size_of::<VmaMemoryUsage>(), align_of::<VmaMemoryUsage>()]);
    structure!(
        rust,
        VmaVulkanFunctions,
        vk_get_instance_proc_addr,
        vk_get_device_proc_addr,
        vk_get_physical_device_properties,
        vk_get_physical_device_memory_properties,
        vk_allocate_memory,
        vk_free_memory,
        vk_map_memory,
        vk_unmap_memory,
        vk_flush_mapped_memory_ranges,
        vk_invalidate_mapped_memory_ranges,
        vk_bind_buffer_memory,
        vk_bind_image_memory,
        vk_get_buffer_memory_requirements,
        vk_get_image_memory_requirements,
        vk_create_buffer,
        vk_destroy_buffer,
        vk_create_image,
        vk_destroy_image,
        vk_cmd_copy_buffer,
        vk_get_buffer_memory_requirements_2_khr,
        vk_get_image_memory_requirements_2_khr,
        vk_bind_buffer_memory_2_khr,
        vk_bind_image_memory_2_khr,
        vk_get_physical_device_memory_properties_2_khr,
        vk_get_device_buffer_memory_requirements,
        vk_get_device_image_memory_requirements,
        vk_get_memory_win32_handle_khr,
        vk_get_physical_device_properties_2_khr
    );
    structure!(
        rust,
        VmaAllocatorCreateInfo,
        flags,
        physical_device,
        device,
        preferred_large_heap_block_size,
        p_allocation_callbacks,
        p_device_memory_callbacks,
        p_heap_size_limit,
        p_vulkan_functions,
        instance,
        vulkan_api_version,
        p_type_external_memory_handle_types
    );
    structure!(rust, VmaAllocationCreateInfo, flags, usage, required_flags, preferred_flags, memory_type_bits, pool, p_user_data, priority, min_alignment);
    structure!(rust, VmaAllocationInfo, memory_type, device_memory, offset, size, p_mapped_data, p_user_data, p_name);
    structure!(rust, VmaStatistics, block_count, allocation_count, block_bytes, allocation_bytes);
    structure!(rust, VmaBudget, statistics, usage, budget);
    for (nom, flag) in VmaAllocatorCreateFlags::all().iter_names() {
        rust.ajouter(nom, [flag.bits() as usize, 0]);
    }
    for (nom, flag) in VmaAllocationCreateFlags::all().iter_names() {
        rust.ajouter(nom, [flag.bits() as usize, 0]);
    }
    let usages = [
        ("VMA_MEMORY_USAGE_UNKNOWN", VmaMemoryUsage::VMA_MEMORY_USAGE_UNKNOWN),
        ("VMA_MEMORY_USAGE_GPU_ONLY", VmaMemoryUsage::VMA_MEMORY_USAGE_GPU_ONLY),
        ("VMA_MEMORY_USAGE_CPU_ONLY", VmaMemoryUsage::VMA_MEMORY_USAGE_CPU_ONLY),
        ("VMA_MEMORY_USAGE_CPU_TO_GPU", VmaMemoryUsage::VMA_MEMORY_USAGE_CPU_TO_GPU),
        ("VMA_MEMORY_USAGE_GPU_TO_CPU", VmaMemoryUsage::VMA_MEMORY_USAGE_GPU_TO_CPU),
        ("VMA_MEMORY_USAGE_CPU_COPY", VmaMemoryUsage::VMA_MEMORY_USAGE_CPU_COPY),
        ("VMA_MEMORY_USAGE_GPU_LAZILY_ALLOCATED", VmaMemoryUsage::VMA_MEMORY_USAGE_GPU_LAZILY_ALLOCATED),
        ("VMA_MEMORY_USAGE_AUTO", VmaMemoryUsage::VMA_MEMORY_USAGE_AUTO),
        ("VMA_MEMORY_USAGE_AUTO_PREFER_DEVICE", VmaMemoryUsage::VMA_MEMORY_USAGE_AUTO_PREFER_DEVICE),
        ("VMA_MEMORY_USAGE_AUTO_PREFER_HOST", VmaMemoryUsage::VMA_MEMORY_USAGE_AUTO_PREFER_HOST),
    ];
    for (nom, usage) in usages {
        rust.ajouter(nom, [usage.0 as usize, 0]);
    }

    let mut nombre = 0;
    // SAFETY: la fonction écrit `nombre`, et renvoie un tableau statique de cette taille.
    let vma = unsafe { slice::from_raw_parts(oxydoras_vma_mesures(&mut nombre), nombre) };
    // SAFETY: chaque nom est un littéral C.
    let vma: Vec<_> = vma.iter().map(|mesure| (unsafe { CStr::from_ptr(mesure.nom) }.to_str().unwrap(), mesure.valeurs)).collect();

    // Dans l'ordre : la liste C++ suit celle du binding.
    for ((nom_rust, valeurs_rust), (nom_vma, valeurs_vma)) in rust.0.iter().zip(&vma) {
        assert_eq!(nom_commun(nom_rust), nom_commun(nom_vma), "les deux listes ne se suivent plus");
        assert_eq!(valeurs_rust, valeurs_vma, "{nom_vma} : à gauche le binding, à droite VMA");
    }
    assert_eq!(rust.0.len(), vma.len(), "une des deux listes est plus longue");
}
