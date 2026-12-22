//! Exemple : étendre une structure avec `push_next`. Ces tests n'ont pas besoin de pilote Vulkan.

use oxydoras_vulkan::binding::vk_chain::{VkBaseOutStructure, VkTaggedStructure};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_constants::VkInfoStructureType;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_device_create_info::VkDeviceCreateInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_1::vk_physical_device_features_2::VkPhysicalDeviceFeatures2;
use oxydoras_vulkan::binding::vk_vulkan_1_2::vk_physical_device_descriptor_indexing_features::VkPhysicalDeviceDescriptorIndexingFeatures;
use oxydoras_vulkan::binding::vk_vulkan_1_3::vk_physical_device_dynamic_rendering_features::VkPhysicalDeviceDynamicRenderingFeatures;

/// Suit les `p_next` comme le ferait un pilote, et renvoie le type de chaque structure trouvée.
fn chaine<T>(structure: &T) -> Vec<VkInfoStructureType> {
    let mut types = Vec::new();
    // SAFETY: les structures passées ici commencent toutes par `s_type` puis `p_next`.
    unsafe {
        let mut suivante = (*(structure as *const T).cast::<VkBaseOutStructure>()).p_next;
        while !suivante.is_null() {
            types.push((*suivante).s_type);
            suivante = (*suivante).p_next;
        }
    }
    types
}

/// Ne compile que si `T` peut entrer dans une chaîne.
fn est_chainable<T: VkTaggedStructure>(_: &T) {}

#[test]
fn la_derniere_structure_ajoutee_est_en_tete() {
    let mut dynamic_rendering = VkPhysicalDeviceDynamicRenderingFeatures::enabled();
    let mut descriptor_indexing = VkPhysicalDeviceDescriptorIndexingFeatures::default();
    est_chainable(&dynamic_rendering);

    let info = VkDeviceCreateInfo::default().push_next(&mut dynamic_rendering).push_next(&mut descriptor_indexing);

    assert_eq!(
        chaine(&info),
        [
            VkInfoStructureType::VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_INDEXING_FEATURES,
            VkInfoStructureType::VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DYNAMIC_RENDERING_FEATURES,
        ]
    );
}

#[test]
fn une_chaine_peut_en_contenir_une_autre() {
    let mut descriptor_indexing = VkPhysicalDeviceDescriptorIndexingFeatures::default();
    let mut dynamic_rendering = VkPhysicalDeviceDynamicRenderingFeatures::enabled();
    let mut features = VkPhysicalDeviceFeatures2::default().push_next(&mut descriptor_indexing);

    let info = VkDeviceCreateInfo::default().push_next(&mut dynamic_rendering).push_next(&mut features);

    // `features` arrive avec sa propre chaîne, et rien n'est perdu.
    assert_eq!(chaine(&info).len(), 3);
}

#[test]
fn une_structure_peut_resservir_dans_une_autre_chaine() {
    let mut dynamic_rendering = VkPhysicalDeviceDynamicRenderingFeatures::enabled();
    {
        let mut descriptor_indexing = VkPhysicalDeviceDescriptorIndexingFeatures::default();
        let info = VkDeviceCreateInfo::default().push_next(&mut descriptor_indexing).push_next(&mut dynamic_rendering);
        assert_eq!(chaine(&info).len(), 2);
    }

    // `descriptor_indexing` n'existe plus : `dynamic_rendering` ne doit plus pointer dessus.
    let info = VkDeviceCreateInfo::default().push_next(&mut dynamic_rendering);
    assert_eq!(chaine(&info).len(), 1);
}
