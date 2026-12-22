//! Exemple : mesurer le temps que prend une copie sur le GPU, avec deux timestamps.

mod commun;

use commun::{Buffer, Contexte, verifier};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_flags::{VkBufferUsageFlags, VkQueryResultFlags};
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_physical_device_properties::VkPhysicalDeviceProperties;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_query_pool_create_info::VkQueryPoolCreateInfo;
use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_types::VkBufferCopy;
use oxydoras_vulkan::binding::vk_vulkan_1_3::vk_flags::VkPipelineStageFlags2;

#[test]
fn mesure_une_copie() {
    let contexte = Contexte::new();
    let (vk, device) = (contexte.vulkan.v1_0(), &contexte.device);

    // Une queue peut ne pas savoir mesurer le temps : elle annonce alors 0 bit.
    let mut familles = Vec::new();
    vk.vk_get_physical_device_queue_family_properties(&contexte.physical_device, &mut familles);
    if familles[contexte.famille as usize].timestamp_valid_bits == 0 {
        eprintln!("test ignoré : cette queue ne gère pas les timestamps");
        return;
    }

    let taille = 16 * 1024 * 1024;
    let source = Buffer::new(&contexte, taille, VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_SRC_BIT);
    let destination = Buffer::new(&contexte, taille, VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_DST_BIT);
    source.ecrire(&vec![7u8; taille as usize]);

    // Le GPU écrit ses mesures dans un query pool.
    let info = VkQueryPoolCreateInfo { query_count: 2, ..Default::default() }; // des timestamps par défaut
    let mut mesures = VkNonDispatchableHandle::null();
    verifier(vk.vk_create_query_pool(device, &info, &mut mesures), "vkCreateQueryPool");

    contexte.executer(|commandes| {
        let v1_3 = contexte.vulkan.v1_3();
        vk.vk_cmd_reset_query_pool(commandes, mesures, 0, 2);
        v1_3.vk_cmd_write_timestamp_2(commandes, VkPipelineStageFlags2::VK_PIPELINE_STAGE_2_NONE, mesures, 0);
        vk.vk_cmd_copy_buffer(commandes, source.handle, destination.handle, &[VkBufferCopy::full(taille)]);
        // `COPY` attend la fin de la copie. Cette étape ne tient que sur 64 bits, d'où la version 2.
        v1_3.vk_cmd_write_timestamp_2(commandes, VkPipelineStageFlags2::VK_PIPELINE_STAGE_2_COPY_BIT, mesures, 1);
    });

    let mut temps = [0u64; 2];
    // SAFETY: `temps` a la place des deux valeurs de 64 bits demandées.
    let resultat = unsafe {
        vk.vk_get_query_pool_results(
            device,
            mesures,
            0,
            2,
            size_of_val(&temps),
            temps.as_mut_ptr().cast(),
            size_of::<u64>() as u64,
            VkQueryResultFlags::VK_QUERY_RESULT_64_BIT | VkQueryResultFlags::VK_QUERY_RESULT_WAIT_BIT,
        )
    };
    verifier(resultat, "vkGetQueryPoolResults");
    assert!(temps[1] > temps[0], "la copie doit prendre du temps : {temps:?}");

    // Un timestamp compte des unités propres au GPU, de `timestamp_period` nanosecondes.
    let mut proprietes = VkPhysicalDeviceProperties::default();
    vk.vk_get_physical_device_properties(&contexte.physical_device, &mut proprietes);
    let duree = (temps[1] - temps[0]) as f64 * proprietes.limits.timestamp_period as f64;
    println!("copie de 16 Mio : {:.2} ms", duree / 1e6); // visible avec --nocapture

    vk.vk_destroy_query_pool(device, mesures);
    source.detruire(&contexte);
    destination.detruire(&contexte);
}
