use std::fmt::{Display, Formatter};

/// L'importance d'une ressource qui manque, de la plus pressée à la moins pressée. Le thread de chargement lit la plus pressée d'abord, et le GPU la
/// reçoit d'abord.
///
/// Le moteur choisit seul entre [`High`](Self::High), [`Normal`](Self::Normal) et [`Low`](Self::Low), selon la distance entre la caméra et l'objet le
/// plus proche qui s'en sert : voir [`PriorityDistances`]. Il recommence à chaque frame. À égalité, l'objet le plus proche passe d'abord.
///
/// Le jeu peut en imposer une, avec [`Textures::request_with`](crate::rendering::asset::Textures::request_with) ou
/// [`Scene::request`](crate::scene::Scene::request). Elle ne dépend alors plus de la distance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Priority {
    /// Avant tout le reste. Jamais choisie par le moteur.
    Urgent,
    High,
    /// Aussi celle d'une ressource demandée par le jeu, tant qu'aucun objet dessiné ne s'en sert.
    Normal,
    Low,
    /// Quand rien d'autre n'attend, comme pour préparer la pièce suivante. Jamais choisie par le moteur.
    Background,
}

impl Priority {
    pub const ALL: [Self; 5] = [Self::Urgent, Self::High, Self::Normal, Self::Low, Self::Background];
}

/// Pour l'afficher telle quelle.
impl Display for Priority {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.pad(match self {
            Priority::Urgent => "urgente",
            Priority::High => "haute",
            Priority::Normal => "normale",
            Priority::Low => "basse",
            Priority::Background => "de fond",
        })
    }
}

/// Jusqu'où va chaque priorité choisie par le moteur, en mètres. Une distance se mesure jusqu'à l'origine de l'objet, car la taille d'un mesh n'est
/// pas connue avant sa lecture. À régler avec [`Assets::set_priority_distances`](crate::rendering::asset::Assets::set_priority_distances).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PriorityDistances {
    /// En dessous, [`Priority::High`].
    pub high: f32,
    /// En dessous, [`Priority::Normal`]. Au-delà, [`Priority::Low`].
    pub normal: f32,
}

impl Default for PriorityDistances {
    fn default() -> Self {
        Self { high: 30.0, normal: 100.0 }
    }
}

impl PriorityDistances {
    fn priority(&self, distance: f32) -> Priority {
        if distance < self.high {
            Priority::High
        } else if distance < self.normal {
            Priority::Normal
        } else {
            Priority::Low
        }
    }
}

/// La place d'une ressource dans la file : la plus petite passe d'abord. L'ordre des champs compte.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Rank {
    pub priority: Priority,
    /// Les bits d'un nombre positif, qui se rangent comme lui.
    distance: u32,
    /// L'ordre des demandes.
    sequence: u64,
}

impl Rank {
    /// `distance` manque si aucun objet dessiné ne se sert de la ressource.
    pub(super) fn new(forced: Option<Priority>, distance: Option<f32>, distances: &PriorityDistances, sequence: u64) -> Self {
        let priority = forced.or(distance.map(|distance| distances.priority(distance))).unwrap_or(Priority::Normal);
        Self { priority, distance: distance.unwrap_or(f32::INFINITY).max(0.0).to_bits(), sequence }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_most_pressing_comes_first() {
        let distances = PriorityDistances::default();
        let rank = |forced, distance, sequence| Rank::new(forced, distance, &distances, sequence);
        let expected = [
            rank(Some(Priority::Urgent), Some(500.0), 9),
            rank(None, Some(1.0), 8),
            rank(None, Some(29.0), 1),
            rank(None, Some(31.0), 7),
            rank(None, None, 2), // demandée par le jeu, et pas encore dessinée
            rank(None, None, 3),
            rank(None, Some(200.0), 0),
            rank(Some(Priority::Background), Some(1.0), 0),
        ];
        assert!(expected.is_sorted(), "{expected:?}");
        assert!(Priority::ALL.is_sorted());
    }
}
