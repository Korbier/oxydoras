use oxydoras_core::error::GameError;
use oxydoras_core::rendering::{RenderContext, RenderFrame, Renderer};
use oxydoras_core::application::stats::Stats;
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::timestamp_pool::TimestampPool;

/// Le nom de la mesure du CPU. Rangée sous `rendu`, l'étape du moteur dont elle fait partie.
const COMMANDS: &str = "rendu::commandes";

/// Mesure le temps que prend un autre `Renderer`, sur le CPU et sur le GPU.
///
/// Le render graph le fait tout seul pour ses passes, voir l'exemple 1013. Mais le `Renderer` de l'exemple 1004 n'a pas de graphe.
pub struct TimedRenderer<R> {
    renderer: R,
    /// Un par frame en vol. Vide si le GPU ne sait pas mesurer le temps.
    pools: Vec<TimestampPool>,
}

impl<R: Renderer> TimedRenderer<R> {
    pub fn new(context: &RenderContext, renderer: R) -> Result<Self, VkError> {
        let pool_count = if TimestampPool::is_supported(context.device) { context.frames_in_flight } else { 0 };
        // Deux timestamps par image : avant et après.
        let pools = (0..pool_count).map(|_| TimestampPool::new(context.device, 2)).collect::<Result<_, _>>()?;
        Ok(Self { renderer, pools })
    }
}

impl<R: Renderer> Renderer for TimedRenderer<R> {
    fn render(&mut self, frame: &RenderFrame) -> Result<(), GameError> {
        let _timer = frame.stats.scoped_timer(COMMANDS);
        let pool = self.pools.get(frame.index);
        if let Some(pool) = pool {
            // Les mesures d'il y a quelques images : le GPU a fini celle-là, donc rien n'attend. Le premier timestamp vaut toujours zéro.
            if let Some(&[_, duration]) = pool.read()?.as_deref() {
                frame.stats.record_gpu("scène", duration);
            }
            frame.commands.reset_timestamps(pool);
            frame.commands.write_timestamp(pool)?;
        }

        self.renderer.render(frame)?;

        if let Some(pool) = pool {
            frame.commands.write_timestamp(pool)?;
        }
        Ok(())
    }
}

/// Où passe le temps d'une image, en une ligne.
///
/// Le CPU et le GPU travaillent en même temps : une image dure aussi longtemps que le plus lent des deux. Si le GPU prend
/// presque toute l'image, c'est lui qui limite, et le CPU passe le reste à l'attendre.
pub fn summary(stats: &Stats) -> String {
    let milliseconds = |names: &[&str]| stats.cpu.iter().filter(|time| names.contains(&time.name.as_str())).map(|time| time.average.as_secs_f64() * 1000.0).sum::<f64>();
    // Les noms donnés par le moteur, sauf `COMMANDS`. L'envoi est à part : le pilote peut aussi y attendre.
    let work = milliseconds(&["entrées", "simulation", "vue", COMMANDS]);
    let submission = milliseconds(&["rendu::envoi et présentation"]);
    let wait = milliseconds(&["attente du GPU", "rendu::attente de l'écran"]);
    let commands = milliseconds(&[COMMANDS]);
    let gpu = stats.gpu.first().map_or("non mesuré".to_string(), |time| format!("{:.2} ms", time.average.as_secs_f64() * 1000.0));

    let frame = stats.frame.average.as_secs_f64() * 1000.0;
    format!("{frame:.2} ms par image | CPU : travail {work:.2} ms (dont commandes {commands:.2}), envoi {submission:.2} ms, attente {wait:.2} ms | GPU : {gpu}")
}
