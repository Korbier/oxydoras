//! Ce que les exemples partagent : l'affichage de leurs commandes dans la console. Rien ici ne concerne le moteur.

/// Une commande : ce qu'il faut faire, puis son effet.
pub type Control = (&'static str, &'static str);

/// Les commandes de `FreeCameraController`.
pub const FREE_CAMERA: &[Control] = &[("ZQSD ou les flèches", "se déplacer (WASD sur un clavier QWERTY)"), ("Page préc. / Page suiv.", "monter / descendre"), ("Souris, bouton droit tenu", "regarder autour de soi")];

/// La fenêtre des mesures de temps du moteur, `StatsPanel` ou `StatsOverlay`.
pub const STATS: &[Control] = &[("F1", "ouvrir ou fermer la fenêtre des mesures de temps")];

/// À mettre en dernier.
pub const QUIT: &[Control] = &[("Échap", "quitter")];

/// Affiche dans la console ce qu'on peut faire dans l'exemple. À appeler au début de `main` : les messages du moteur viennent après.
///
/// ```
/// use oxydoras_example::{FREE_CAMERA, QUIT, STATS, print_controls};
///
/// print_controls(&[&[("Espace", "changer de terrain")], FREE_CAMERA, STATS, QUIT]);
/// ```
pub fn print_controls(groups: &[&[Control]]) {
    println!("{}", format_controls(groups));
}

/// Une commande par ligne, les effets alignés.
fn format_controls(groups: &[&[Control]]) -> String {
    let controls = groups.concat();
    let width = controls.iter().map(|(action, _)| action.chars().count()).max().unwrap_or(0);
    let lines: String = controls.iter().map(|(action, effect)| format!("  {action:<width$}  {effect}\n")).collect();
    format!("\nCommandes :\n{lines}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn effects_are_aligned() {
        let text = format_controls(&[&[("Espace", "sauter")], QUIT]);
        assert_eq!(text, "\nCommandes :\n  Espace  sauter\n  Échap   quitter\n");
    }
}
