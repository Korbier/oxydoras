use std::sync::Arc;
use crate::binding::vk_vulkan_1_0::vk_constants::VkResult;
use crate::binding::vk_vulkan_1_0::vk_flags::VkQueryResultFlags;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::binding::vk_vulkan_1_0::vk_query_pool_create_info::VkQueryPoolCreateInfo;
use crate::errors::vk_error::VkError;
use crate::wrappers::RawDevice;

/// Un query pool de timestamps, le seul type que le moteur utilise.
#[derive(Debug)]
pub struct RawQueryPool {
    vk_handle: VkNonDispatchableHandle,
    query_count: u32,
    device: Arc<RawDevice>,
}

impl RawQueryPool {
    pub fn new(device: &Arc<RawDevice>, query_count: u32) -> Result<Self, VkError> {
        let create_info = VkQueryPoolCreateInfo::default().query_count(query_count);

        let mut vk_handle = VkNonDispatchableHandle::default();
        // SAFETY: le device est valide, et la description ne contient que des données qui vivent jusqu'à la fin de l'appel.
        unsafe { device.vulkan().v1_0().vk_create_query_pool(&device.handle(), &create_info, &mut vk_handle) }.into_result()?;

        Ok(Self { vk_handle, query_count, device: Arc::clone(device) })
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.vk_handle
    }

    pub fn query_count(&self) -> u32 {
        self.query_count
    }

    /// Les `count` premiers résultats, sans attendre. `None` si le GPU ne les a pas tous écrits.
    ///
    /// # Panics
    /// Si le pool a moins de `count` requêtes.
    pub fn results(&self, count: u32) -> Result<Option<Vec<u64>>, VkError> {
        assert!(count <= self.query_count, "{count} résultats demandés à un pool qui en a {}", self.query_count);
        if count == 0 {
            return Ok(Some(Vec::new()));
        }

        let mut results = vec![0u64; count as usize];
        // SAFETY: le pool et son device sont valides tant que `self` existe, et `results` a la place des `count` valeurs de 64 bits.
        let result = unsafe {
            self.device.vulkan().v1_0().vk_get_query_pool_results(
                &self.device.handle(),
                self.vk_handle,
                0,
                count,
                size_of_val(results.as_slice()),
                results.as_mut_ptr().cast(),
                size_of::<u64>() as u64,
                VkQueryResultFlags::VK_QUERY_RESULT_64_BIT,
            )
        };
        match result {
            VkResult::VK_SUCCESS => Ok(Some(results)),
            VkResult::VK_NOT_READY => Ok(None),
            error => Err(error.into()),
        }
    }
}

impl Drop for RawQueryPool {
    fn drop(&mut self) {
        // SAFETY: le handle vient de `new`, et `Drop` ne passe qu'une fois. Le GPU ne doit plus s'en servir : voir `wrappers`.
        unsafe { self.device.vulkan().v1_0().vk_destroy_query_pool(&self.device.handle(), self.vk_handle) };
    }
}
