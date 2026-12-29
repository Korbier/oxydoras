use oxydoras_core::application::stats::Stats;

/// Où passe le temps d'une image, en une ligne.
///
/// Le CPU et le GPU travaillent en même temps : une image dure aussi longtemps que le plus lent des deux. Si le GPU prend
/// presque toute l'image, c'est lui qui limite, et le CPU passe le reste à l'attendre.
pub fn summary(stats: &Stats) -> String {
    let milliseconds = |names: &[&str]| stats.cpu.iter().filter(|time| names.contains(&time.name.as_str())).map(|time| time.average.as_secs_f64() * 1000.0).sum::<f64>();
    // Les noms donnés par le moteur. L'envoi est à part : le pilote peut aussi y attendre.
    let work = milliseconds(&["entrées", "simulation", "vue", "rendu::commandes"]);
    let submission = milliseconds(&["rendu::envoi et présentation"]);
    let wait = milliseconds(&["attente du GPU", "rendu::attente de l'écran"]);
    let commands = milliseconds(&["rendu::commandes"]);
    let gpu = stats.gpu.first().map_or("non mesuré".to_string(), |time| format!("{:.2} ms", time.average.as_secs_f64() * 1000.0));

    let frame = stats.frame.average.as_secs_f64() * 1000.0;
    format!("{frame:.2} ms par image | CPU : travail {work:.2} ms (dont commandes {commands:.2}), envoi {submission:.2} ms, attente {wait:.2} ms | GPU : {gpu}")
}
