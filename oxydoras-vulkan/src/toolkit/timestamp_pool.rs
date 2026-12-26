use std::cell::Cell;
use std::time::Duration;
use crate::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;
use crate::errors::vk_error::VkError;
use crate::toolkit::context::device::Device;
use crate::wrappers::RawQueryPool;

/// Mesure le temps du GPU : il y note l'heure à chaque [`CommandBuffer::write_timestamp`](crate::toolkit::command::command_buffer::CommandBuffer::write_timestamp).
///
/// Dans une boucle de frames, il en faut un par frame en vol : le GPU écrit encore dans les précédents. À chaque frame, une fois sa fence
/// attendue :
///
/// 1. `read` donne les mesures de la dernière fois ;
/// 2. `CommandBuffer::reset_timestamps` vide le pool ;
/// 3. `CommandBuffer::write_timestamp`, avant et après ce qu'il faut mesurer.
///
/// Le garder jusqu'à ce que le GPU ait fini de s'en servir.
#[derive(Debug)]
pub struct TimestampPool {
    raw_query_pool: RawQueryPool,
    /// Le nombre de timestamps demandés depuis le dernier `reset_timestamps`.
    written: Cell<u32>,
    /// Le compteur du GPU n'a pas toujours 64 bits : les autres n'ont pas de sens.
    valid_bits: u64,
    /// En nanosecondes.
    period: f64,
}

impl TimestampPool {
    /// La queue graphique de ce GPU sait-elle mesurer le temps ? Presque tous les GPU de PC le savent.
    pub fn is_supported(device: &Device) -> bool {
        valid_bit_count(device) > 0
    }

    /// `capacity` : le nombre de timestamps entre deux `reset_timestamps`, au moins 1. Pour la queue graphique.
    ///
    /// Renvoie `VkError::TimestampsNotSupported` si [`is_supported`](Self::is_supported) est faux.
    pub fn new(device: &Device, capacity: u32) -> Result<Self, VkError> {
        let bit_count = valid_bit_count(device);
        if bit_count == 0 {
            return Err(VkError::TimestampsNotSupported);
        }
        Ok(Self {
            raw_query_pool: RawQueryPool::new(device.raw(), capacity)?,
            written: Cell::new(0),
            valid_bits: u64::MAX >> (64 - bit_count.min(64)),
            period: f64::from(device.physical_device().properties().limits.timestamp_period),
        })
    }

    pub fn capacity(&self) -> u32 {
        self.raw_query_pool.query_count()
    }

    /// Le temps passé entre le premier timestamp et chacun des autres, dans l'ordre. Le premier vaut donc zéro.
    ///
    /// N'attend pas : `None` si le GPU n'a pas fini. À appeler avant `reset_timestamps`.
    pub fn read(&self) -> Result<Option<Vec<Duration>>, VkError> {
        let Some(ticks) = self.raw_query_pool.results(self.written.get())? else { return Ok(None) };
        let first = ticks.first().copied().unwrap_or(0);
        // Le compteur a pu repasser par zéro entre les deux.
        let nanoseconds = |tick: u64| (tick.wrapping_sub(first) & self.valid_bits) as f64 * self.period;
        Ok(Some(ticks.into_iter().map(|tick| Duration::from_nanos(nanoseconds(tick) as u64)).collect()))
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.raw_query_pool.handle()
    }

    pub fn raw(&self) -> &RawQueryPool {
        &self.raw_query_pool
    }

    pub(crate) fn start_again(&self) {
        self.written.set(0);
    }

    /// La place du prochain timestamp.
    pub(crate) fn next_query(&self) -> Result<u32, VkError> {
        let query = self.written.get();
        if query >= self.capacity() {
            return Err(VkError::TimestampPoolFull { capacity: self.capacity() });
        }
        self.written.set(query + 1);
        Ok(query)
    }
}

fn valid_bit_count(device: &Device) -> u32 {
    let family = device.graphic_queue().queue_family_index() as usize;
    device.physical_device().raw().queue_families()[family].properties.timestamp_valid_bits
}
