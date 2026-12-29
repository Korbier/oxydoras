use std::time::Duration;
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::timestamp_pool::TimestampPool;
use crate::rendering::{RenderContext, RenderFrame};

/// Le temps que prend chaque passe sur le GPU.
///
/// Le GPU note l'heure avant la première passe et après chacune. Les résultats se lisent quand la même frame en vol revient : son travail est
/// alors fini, et rien n'attend.
#[derive(Debug)]
pub(in crate::rendering) struct GpuTimers {
    is_supported: bool,
    /// Un par frame en vol, créé à la première frame : le graphe sait alors combien il a de passes.
    pools: Vec<Option<TimestampPool>>,
}

impl GpuTimers {
    pub(in crate::rendering) fn new(context: &RenderContext) -> Self {
        Self {
            is_supported: TimestampPool::is_supported(context.device),
            pools: (0..context.frames_in_flight).map(|_| None).collect(),
        }
    }

    /// Commence les mesures de la frame, et renvoie celles d'il y a quelques frames : une durée par passe, dans l'ordre.
    pub(in crate::rendering) fn start(&mut self, frame: &RenderFrame, pass_count: usize) -> Result<Vec<Duration>, VkError> {
        if !self.is_supported {
            return Ok(Vec::new());
        }
        let place = &mut self.pools[frame.index];
        let times = place.as_ref().map_or(Ok(None), TimestampPool::read)?.unwrap_or_default();

        let capacity = pass_count as u32 + 1;
        let pool = match place.take() {
            Some(pool) if pool.capacity() >= capacity => pool,
            // Des passes ont été ajoutées. L'ancien ne sert plus : le GPU a fini cette frame.
            _ => TimestampPool::new(frame.staging.device, capacity)?,
        };
        let pool = place.insert(pool);
        frame.commands.reset_timestamps(pool);
        frame.commands.write_timestamp(pool)?;
        Ok(times.windows(2).map(|pair| pair[1].saturating_sub(pair[0])).collect())
    }

    /// À appeler après chaque passe.
    pub(in crate::rendering) fn end_pass(&self, frame: &RenderFrame) -> Result<(), VkError> {
        self.pools[frame.index].as_ref().map_or(Ok(()), |pool| frame.commands.write_timestamp(pool))
    }
}
