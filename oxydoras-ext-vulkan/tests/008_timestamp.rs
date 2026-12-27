//! Exemple : mesurer le temps que prend une copie sur le GPU, avec deux timestamps.

mod common;

use common::{Buffer, TestContext, check};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_flags::{VkBufferUsageFlags, VkQueryResultFlags};
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_physical_device_properties::VkPhysicalDeviceProperties;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_query_pool_create_info::VkQueryPoolCreateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_types::VkBufferCopy;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_3::vk_flags::VkPipelineStageFlags2;

#[test]
fn measures_a_copy() {
    let context = TestContext::new();
    let (vk, device) = (context.vulkan.v1_0(), &context.device);

    // Une queue peut ne pas savoir mesurer le temps : elle annonce alors 0 bit.
    let families = unsafe { vk.vk_get_physical_device_queue_family_properties(&context.physical_device) };
    if families[context.family as usize].timestamp_valid_bits == 0 {
        eprintln!("test ignoré : cette queue ne gère pas les timestamps");
        return;
    }

    let size = 16 * 1024 * 1024;
    let source = Buffer::new(&context, size, VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_SRC_BIT);
    let destination = Buffer::new(&context, size, VkBufferUsageFlags::VK_BUFFER_USAGE_TRANSFER_DST_BIT);
    source.write(&vec![7u8; size as usize]);

    // Le GPU écrit ses mesures dans un query pool.
    let info = VkQueryPoolCreateInfo::default().query_count(2); // des timestamps par défaut
    let mut query_pool = VkNonDispatchableHandle::null();
    check(unsafe { vk.vk_create_query_pool(device, &info, &mut query_pool) }, "vkCreateQueryPool");

    context.execute(|commands| {
        let v1_3 = context.vulkan.v1_3();
        unsafe {
            vk.vk_cmd_reset_query_pool(commands, query_pool, 0, 2);
            v1_3.vk_cmd_write_timestamp_2(commands, VkPipelineStageFlags2::VK_PIPELINE_STAGE_2_NONE, query_pool, 0);
            vk.vk_cmd_copy_buffer(commands, source.handle, destination.handle, &[VkBufferCopy::full(size)]);
        }

        // `COPY` attend la fin de la copie. Cette étape ne tient que sur 64 bits, d'où la version 2.
        unsafe { v1_3.vk_cmd_write_timestamp_2(commands, VkPipelineStageFlags2::VK_PIPELINE_STAGE_2_COPY_BIT, query_pool, 1) };
    });

    let mut timestamps = [0u64; 2];

    // SAFETY: `timestamps` a la place des deux valeurs de 64 bits demandées.
    let result = unsafe {
        vk.vk_get_query_pool_results(device, query_pool, 0, 2, size_of_val(&timestamps), timestamps.as_mut_ptr().cast(), size_of::<u64>() as u64, VkQueryResultFlags::VK_QUERY_RESULT_64_BIT | VkQueryResultFlags::VK_QUERY_RESULT_WAIT_BIT)
    };
    check(result, "vkGetQueryPoolResults");
    assert!(timestamps[1] > timestamps[0], "la copie doit prendre du temps : {timestamps:?}");

    // Un timestamp compte des unités propres au GPU, de `timestamp_period` nanosecondes.
    let mut properties = VkPhysicalDeviceProperties::default();
    unsafe { vk.vk_get_physical_device_properties(&context.physical_device, &mut properties) };
    let duration = (timestamps[1] - timestamps[0]) as f64 * properties.limits.timestamp_period as f64;
    println!("copie de 16 Mio : {:.2} ms", duration / 1e6); // visible avec --nocapture

    unsafe { vk.vk_destroy_query_pool(device, query_pool) };
    source.destroy(&context);
    destination.destroy(&context);
}
